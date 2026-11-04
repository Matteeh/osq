//! Proves the pass's reading of changes across trees, their next task and the holds.

mod pass_support;

use std::error::Error as _;
use std::io;
use std::path::{Path, PathBuf};

use osq_kernel_config::{Config, ConfigError};
use osq_kernel_loop::{
    ActiveState, HeldPause, LoopError, PassChange, PassError, active_schedule, pass_changes,
    read_holds,
};
use osq_kernel_storage::{StorageError, timestamp_ms};
use osq_kernel_vcs::VcsError;
use pass_support::{
    approved, autopilot_stop, change_regressed, change_with_tasks, copy_tree, dead, done,
    osq_worktree, pause, repository, running_lock, scratch,
};

/// The loop kernel's fixture repository.
fn fixture_repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join("repo")
}

/// The default config with git on, for a test repository.
fn git_on() -> Config {
    let mut config = Config::default();
    config.vcs.enabled = true;
    config
}

/// The fixed time the hold rows read at.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// Builds a root with two active changes and reads its changes.
fn two_changes(test: &str, row: &str) -> (PathBuf, Vec<PassChange>) {
    let root = scratch(test, row);
    change_with_tasks(&root, "001-a", 1);
    change_with_tasks(&root, "002-b", 1);
    let changes = pass_changes(&root, &Config::default())
        .expect("the two changes read")
        .changes;
    (root, changes)
}

/// Proves every row of "Changes across trees".
///
/// Covers: rust-loop/changes-across-trees
#[test]
fn changes_across_trees() {
    let root = scratch("pass_changes", "changes-across-trees");
    repository(&root, &[("src/a.txt", "base\n")]);
    let checkout = change_with_tasks(&root, "001-a", 1);
    let worktree_change = change_with_tasks(&root, "002-b", 2);
    approved(&worktree_change);
    done(&worktree_change, "1");
    let worktree = osq_worktree(&root, "002-b");

    let found = pass_changes(&root, &git_on()).expect("the changes across trees read");

    assert_eq!(found.changes.len(), 2);
    let first = &found.changes[0];
    assert_eq!(first.id, "001");
    assert_eq!(first.folder, "001-a");
    assert_eq!(
        first.state,
        ActiveState::Queued(osq_core::ScheduleState::NeedsApproval)
    );
    assert_eq!(first.next_task, None);
    assert_eq!(first.path, checkout);
    let second = &found.changes[1];
    assert_eq!(second.id, "002");
    assert_eq!(second.folder, "002-b");
    assert_eq!(second.state, ActiveState::Running);
    assert_eq!(second.next_task.as_deref(), Some("2"));
    assert_eq!(second.path, worktree.join("openspec/changes/002-b"));
    assert!(second.path.starts_with(&worktree));
    assert_eq!(found.start, Vec::<String>::new());
    let off = pass_changes(&root, &Config::default()).expect("git off reads the checkout");
    assert_eq!(off.changes.len(), 1);
    assert_eq!(off.changes[0].folder, "001-a");
    pass_errors_display();
}

/// Proves every row of "Changes with git off".
///
/// Covers: rust-loop/changes-with-git-off
#[test]
fn changes_with_git_off() {
    let root = scratch("pass_changes", "changes-with-git-off");
    copy_tree(&fixture_repo(), &root);
    let expected = active_schedule(&root).expect("the fixture schedules");
    let found = pass_changes(&root, &Config::default()).expect("the copy reads");

    assert_eq!(found.start, vec!["006", "009"]);
    let asked: Vec<(String, String, ActiveState)> = found
        .changes
        .iter()
        .map(|change| {
            (
                change.id.clone(),
                change.folder.clone(),
                change.state.clone(),
            )
        })
        .collect();
    let wanted: Vec<(String, String, ActiveState)> = expected
        .changes
        .iter()
        .map(|change| {
            (
                change.id.clone(),
                change.folder.clone(),
                change.state.clone(),
            )
        })
        .collect();
    assert_eq!(asked, wanted);

    let enabled_root = scratch("pass_changes", "git-off-enabled-without-repository");
    change_with_tasks(&enabled_root, "001-a", 1);
    let found = pass_changes(&enabled_root, &git_on()).expect("the root's change reads");
    assert_eq!(found.changes.len(), 1);
    assert_eq!(found.changes[0].folder, "001-a");
}

/// Proves every row of "Next task by markers".
///
/// Covers: rust-loop/next-task-by-markers
#[test]
fn next_task_by_markers() {
    let rows = [
        "none",
        "done-1",
        "done-all",
        "done-1-dead-2",
        "regressed-change",
        "done-1-lock-2",
    ];
    for row in rows {
        let root = scratch("pass_changes", row);
        let change = change_with_tasks(&root, "001-a", 3);
        approved(&change);
        match row {
            "none" => {}
            "done-1" => done(&change, "1"),
            "done-all" => {
                done(&change, "1");
                done(&change, "2");
                done(&change, "3");
            }
            "done-1-dead-2" => {
                done(&change, "1");
                dead(&change, "2");
            }
            "regressed-change" => change_regressed(&change),
            "done-1-lock-2" => {
                done(&change, "1");
                running_lock(&change, "2");
            }
            _ => unreachable!("the row names a marker"),
        }
        let expected = match row {
            "none" => Some("1"),
            "done-1" => Some("2"),
            _ => None,
        };
        let found = pass_changes(&root, &Config::default()).expect("the change reads");
        assert_eq!(found.changes[0].next_task.as_deref(), expected, "{row}");
    }
}

/// Proves every row of "Holds by records".
///
/// Covers: rust-loop/holds-by-records
#[test]
fn holds_by_records() {
    no_holds();
    pause_on_second();
    expired_pause();
    pause_at_now();
    autopilot_record();
}

/// Proves no records give no hold.
fn no_holds() {
    let (root, changes) = two_changes("holds_by_records", "none");
    let holds = read_holds(&root, &changes, now());
    assert_eq!(holds.pause, None);
    assert_eq!(holds.autopilot_stop, None);
    assert!(!holds.starts_held());
}

/// Proves a future pause on the second change holds starts.
fn pause_on_second() {
    let (root, changes) = two_changes("holds_by_records", "future");
    pause(
        &root.join("openspec/changes/002-b"),
        "1",
        "2026-11-04T11:00:00.000Z",
    );
    let holds = read_holds(&root, &changes, now());
    assert_eq!(
        holds.pause,
        Some(HeldPause {
            folder: "002-b".to_owned(),
            task: "1".to_owned(),
            until: "2026-11-04T11:00:00.000Z".to_owned(),
        })
    );
    assert_eq!(holds.autopilot_stop, None);
    assert!(holds.starts_held());
}

/// Proves an expired pause holds nothing.
fn expired_pause() {
    let (root, changes) = two_changes("holds_by_records", "expired");
    pause(
        &root.join("openspec/changes/001-a"),
        "1",
        "2026-11-04T09:00:00.000Z",
    );
    let holds = read_holds(&root, &changes, now());
    assert_eq!(holds.pause, None);
    assert_eq!(holds.autopilot_stop, None);
    assert!(!holds.starts_held());
}

/// Proves a pause whose time equals now holds nothing, since it must be after.
fn pause_at_now() {
    let (root, changes) = two_changes("holds_by_records", "now");
    pause(
        &root.join("openspec/changes/001-a"),
        "1",
        "2026-11-04T10:00:00.000Z",
    );
    let holds = read_holds(&root, &changes, now());
    assert_eq!(holds.pause, None);
    assert!(!holds.starts_held());
}

/// Proves an autopilot stop is read but holds no start.
fn autopilot_record() {
    let (root, changes) = two_changes("holds_by_records", "autopilot");
    autopilot_stop(&root, "halted", "x");
    let holds = read_holds(&root, &changes, now());
    assert_eq!(holds.pause, None);
    assert!(!holds.starts_held());
    let stop = holds.autopilot_stop.expect("the stop record reads");
    assert_eq!(stop.reason, "halted");
    assert_eq!(stop.item, "x");
}

/// Proves each pass error displays the error or message it holds.
fn pass_errors_display() {
    let vcs = PassError::Vcs(VcsError::Failed {
        command: "git".to_owned(),
        output: "no".to_owned(),
    });
    assert_eq!(vcs.to_string(), "git failed: no");
    assert!(vcs.source().is_some());
    let read = PassError::Read(LoopError::Storage(StorageError::Read {
        path: PathBuf::from("x"),
        source: io::Error::other("bad"),
    }));
    assert!(read.to_string().contains("failed to read x: bad"));
    assert!(read.source().is_some());
    let config = PassError::Config(ConfigError::Syntax {
        message: "bad".to_owned(),
    });
    assert_eq!(config.to_string(), "osq.toml is not valid TOML: bad");
    assert!(config.source().is_some());
    let output = PassError::Io {
        file: PathBuf::from("x"),
        message: "denied".to_owned(),
    };
    assert_eq!(output.to_string(), "denied");
    assert!(output.source().is_none());
}
