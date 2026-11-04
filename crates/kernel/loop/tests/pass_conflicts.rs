//! Proves the pass's trial-merge conflicts and the lines it records once.

mod pass_support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::{ConflictFoundData, Envelope, Event, event_line};
use osq_core::parse_event_line;
use osq_kernel_config::Config;
use osq_kernel_loop::{Conflict, PassChange, PassError, find_conflicts, pass_changes};
use osq_kernel_storage::timestamp_ms;
use pass_support::{
    change_events, git, osq_worktree, read_change_events, repository, running_change, scratch,
    write_file,
};

/// One built conflict case: its root, its two worktrees and its changes.
struct Case {
    /// The project root.
    root: PathBuf,
    /// The `001-a` worktree.
    first: PathBuf,
    /// The `002-b` worktree.
    second: PathBuf,
    /// Both running changes.
    changes: Vec<PassChange>,
}

/// The default config with git on.
fn git_on() -> Config {
    let mut config = Config::default();
    config.vcs.enabled = true;
    config
}

/// The fixed time the conflict lines carry.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// Writes one file and commits it in a tree.
fn commit_file(tree: &Path, relative: &str, text: &str) {
    write_file(tree, relative, text);
    git(tree, &["add", relative]);
    git(tree, &["commit", "-m", "change"]);
}

/// Builds the repository and worktrees for one conflict row.
fn build(row: &str) -> Case {
    let root = scratch("pass_conflicts", row);
    repository(&root, &[("src/a.txt", "base\n")]);
    running_change(&root, "001-a", 2);
    running_change(&root, "002-b", 2);
    let first_tree = osq_worktree(&root, "001-a");
    let second_tree = osq_worktree(&root, "002-b");
    if row == "against-main" {
        commit_file(&root, "src/a.txt", "main\n");
    }
    match row {
        "no-conflict" => {
            commit_file(&first_tree, "src/b.txt", "one\n");
            commit_file(&second_tree, "src/c.txt", "two\n");
        }
        "against-main" => {
            commit_file(&first_tree, "src/a.txt", "one\n");
            commit_file(&second_tree, "src/c.txt", "two\n");
        }
        "against-earlier" => {
            commit_file(&first_tree, "src/a.txt", "one\n");
            commit_file(&second_tree, "src/a.txt", "two\n");
        }
        _ => panic!("the row names a conflict case"),
    }
    let changes = pass_changes(&root, &git_on())
        .expect("the worktree changes read")
        .changes;
    Case {
        root,
        first: first_tree.join("openspec/changes/001-a"),
        second: second_tree.join("openspec/changes/002-b"),
        changes,
    }
}

/// The branch names and paths the row's conflicts have.
fn expected(row: &str) -> Vec<Conflict> {
    match row {
        "no-conflict" => Vec::new(),
        "against-main" => vec![Conflict {
            folder: "001-a".to_owned(),
            against: "main".to_owned(),
            paths: vec!["src/a.txt".to_owned()],
        }],
        "against-earlier" => vec![Conflict {
            folder: "002-b".to_owned(),
            against: "osq/001-a".to_owned(),
            paths: vec!["src/a.txt".to_owned()],
        }],
        _ => panic!("the row names a conflict case"),
    }
}

/// The branch that gains the row's conflict line.
fn recorded(row: &str) -> Option<&'static str> {
    match row {
        "no-conflict" => None,
        "against-main" => Some("001-a"),
        "against-earlier" => Some("002-b"),
        _ => panic!("the row names a conflict case"),
    }
}

/// The conflict lines of one change, with their timestamps.
fn conflict_lines(change: &Path) -> Vec<(String, String, Vec<String>)> {
    read_change_events(change)
        .lines()
        .filter_map(|line| match parse_event_line(line) {
            Ok(Envelope {
                timestamp,
                event: Event::ConflictFound(data),
            }) => Some((timestamp, data.against, data.paths)),
            _ => None,
        })
        .collect()
}

/// The repository state the trial merge must leave alone.
fn state(case: &Case) -> Vec<String> {
    let mut lines = vec![
        git(&case.root, &["rev-parse", "HEAD"]),
        git(&case.root, &["ls-files", "-s"]),
        git(&case.root, &["status", "--porcelain"]),
    ];
    for branch in ["main", "osq/001-a", "osq/002-b"] {
        lines.push(git(&case.root, &["rev-parse", branch]));
    }
    for tree in [&case.first, &case.second] {
        let worktree = tree
            .ancestors()
            .nth(3)
            .expect("the change folder sits in its worktree");
        lines.push(git(worktree, &["rev-parse", "HEAD"]));
        lines.push(git(worktree, &["ls-files", "-s"]));
        lines.push(git(worktree, &["status", "--porcelain"]));
    }
    lines
}

/// Proves a conflict that differs in one field is recorded again.
fn differing_path_records_again(case: &Case) {
    let file = change_events(&case.first);
    let extra = event_line(&Envelope {
        timestamp: "2026-11-04T10:00:00.000Z".to_owned(),
        event: Event::ConflictFound(ConflictFoundData {
            against: "main".to_owned(),
            paths: vec!["other.txt".to_owned()],
        }),
    });
    let mut text = fs::read_to_string(&file).expect("the conflict file reads");
    text.push_str(&extra);
    text.push('\n');
    fs::write(&file, text).expect("the differing conflict is written");
    let before = conflict_lines(&case.first).len();
    find_conflicts(&case.root, &git_on(), &case.changes, now())
        .expect("the differing conflict is compared");
    assert_eq!(conflict_lines(&case.first).len(), before + 1);
}

/// Proves an unreadable conflict file is an I/O error, not a silent append.
fn invalid_utf8_is_io_error(case: &Case) {
    let file = change_events(&case.first);
    fs::write(&file, [0xff]).expect("the invalid bytes are written");
    let error = find_conflicts(&case.root, &git_on(), &case.changes, now())
        .expect_err("an unreadable conflict file fails");
    assert!(matches!(error, PassError::Io { .. }));
    assert!(error.to_string().contains("valid UTF-8"));
}

/// Proves the recorded timestamp follows the fixed UTC form across dates.
fn timestamp_rows(case: &Case) {
    let rows = [
        (
            timestamp_ms("2026-11-04T10:00:00.000Z"),
            "2026-11-04T10:00:00.000Z",
        ),
        (
            timestamp_ms("2026-11-04T10:30:00.000Z"),
            "2026-11-04T10:30:00.000Z",
        ),
        (
            timestamp_ms("2024-02-29T23:59:59.999Z"),
            "2024-02-29T23:59:59.999Z",
        ),
        (
            timestamp_ms("1969-12-31T23:59:59.999Z"),
            "1969-12-31T23:59:59.999Z",
        ),
        (
            timestamp_ms("2000-02-29T00:00:00.000Z"),
            "2000-02-29T00:00:00.000Z",
        ),
        (
            timestamp_ms("1900-03-01T00:00:00.000Z"),
            "1900-03-01T00:00:00.000Z",
        ),
        (
            timestamp_ms("2000-01-01T00:00:00.000Z"),
            "2000-01-01T00:00:00.000Z",
        ),
        (
            timestamp_ms("1600-03-01T00:00:00.000Z"),
            "1600-03-01T00:00:00.000Z",
        ),
        (Some(-62_167_219_200_000), "0000-01-01T00:00:00.000Z"),
    ];
    for (ms, stamp) in rows {
        let file = change_events(&case.first);
        let _ = fs::remove_file(&file);
        find_conflicts(
            &case.root,
            &git_on(),
            &case.changes,
            ms.expect("the stamp is fixed-form"),
        )
        .expect("the timestamp case records");
        let lines = conflict_lines(&case.first);
        assert_eq!(lines.len(), 1, "{stamp}");
        assert_eq!(lines[0].0, stamp);
    }
}

/// Proves every row of "Conflicts found by trial merge".
///
/// Covers: rust-loop/conflicts-found-by-trial-merge
#[test]
fn conflicts_found_by_trial_merge() {
    for row in ["no-conflict", "against-main", "against-earlier"] {
        let case = build(row);
        let before = state(&case);
        let first = find_conflicts(&case.root, &git_on(), &case.changes, now())
            .expect("the trial merges run");
        assert_eq!(first, expected(row), "{row}");
        assert_eq!(state(&case), before, "{row}");

        let first_lines = (conflict_lines(&case.first), conflict_lines(&case.second));
        let gain = recorded(row);
        let (gained, quiet) = if gain == Some("001-a") {
            (&first_lines.0, &first_lines.1)
        } else {
            (&first_lines.1, &first_lines.0)
        };
        assert!(quiet.is_empty(), "{row}");
        if gain.is_some() {
            let conflict = &expected(row)[0];
            assert_eq!(
                gained,
                &vec![(
                    "2026-11-04T10:00:00.000Z".to_owned(),
                    conflict.against.clone(),
                    conflict.paths.clone(),
                )],
                "{row}"
            );
        } else {
            assert!(gained.is_empty(), "{row}");
        }

        let second = find_conflicts(&case.root, &git_on(), &case.changes, now())
            .expect("the second trial merges run");
        assert_eq!(second, first, "{row}");
        assert_eq!(
            (conflict_lines(&case.first), conflict_lines(&case.second)),
            first_lines,
            "{row}"
        );
        assert_eq!(state(&case), before, "{row}");
        if row == "against-main" {
            differing_path_records_again(&case);
            invalid_utf8_is_io_error(&case);
            timestamp_rows(&case);
        }
    }
}

/// Proves every row of "Conflicts with git off".
///
/// Covers: rust-loop/conflicts-with-git-off
#[test]
fn conflicts_with_git_off() {
    let root = scratch("pass_conflicts", "git-off");
    let change = running_change(&root, "001-a", 1);
    let changes = pass_changes(&root, &Config::default())
        .expect("the change reads")
        .changes;
    let conflicts = find_conflicts(&root, &Config::default(), &changes, now())
        .expect("git off finds no conflict");
    assert_eq!(conflicts, Vec::<Conflict>::new());
    assert!(!change_events(&change).exists());
}
