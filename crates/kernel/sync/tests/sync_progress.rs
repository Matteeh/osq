//! Proves the progress line a sync reports, and when it reports it.

mod support;

use osq_core::event::SyncStopReason;
use osq_kernel_config::{Limits, Timeouts, VcsConfig};
use osq_kernel_sync::{
    SyncKind, SyncOptions, SyncOutcome, SyncRequest, SyncStop, sync_change_reporting,
};
use support::{ChangeTree, SyncRepo};

/// The author every sync commit carries.
const AUTHOR: &str = "osq <osq@example.invalid>";
/// The folder every row syncs.
const FOLDER: &str = "001-orders";
/// The verifier every change carries.
const VERIFY: &str = "node verify.cjs";

/// The options a row uses.
fn options(verify: bool) -> SyncOptions {
    SyncOptions {
        records: false,
        verify,
        tasks: None,
    }
}

/// Runs the sync kernel with a recording report.
fn sync(
    change: &ChangeTree,
    kind: SyncKind,
    options: SyncOptions,
) -> (Result<SyncOutcome, SyncStop>, Vec<String>) {
    let settings = VcsConfig {
        author: Some(AUTHOR.to_owned()),
        ..VcsConfig::default()
    };
    let timeouts = Timeouts::default();
    let limits = Limits::default();
    let request = SyncRequest {
        worktree: &change.path,
        folder: &change.folder,
        kind,
        default_branch: "main",
        settings: &settings,
        timeouts: &timeouts,
        limits: &limits,
        options,
    };
    let mut lines = Vec::new();
    let mut report = |line: &str| lines.push(line.to_owned());
    let result = sync_change_reporting(&request, &[], &mut report);
    (result, lines)
}

/// Adds an archived change with one done task and the proposal's verify.
fn archived_change(repo: &SyncRepo, verify: &str) -> ChangeTree {
    let change = repo.add_worktree(FOLDER);
    repo.write(&change.path, "src/one.txt", "two\n");
    let archived = format!("openspec/changes/archive/{FOLDER}");
    repo.write(
        &change.path,
        &format!("{archived}/proposal.md"),
        format!("---\ntitle: A\nverify: \"{verify}\"\n---\n## Verify\n\nx\n"),
    );
    repo.write(
        &change.path,
        &format!("{archived}/tasks/1.md"),
        format!(
            "---\ntitle: Task 1\nverify: \"{VERIFY}\"\nscope:\n  - src/one.txt\n---\n## Acceptance\n\n- [ ] Task 1 works.\n"
        ),
    );
    repo.write(
        &change.path,
        &format!("{archived}/.run/done/1"),
        "---\n---\n",
    );
    repo.write(&change.path, "verify.cjs", "process.exit(0)\n");
    repo.commit_all(&change.path, "work on 001-orders");
    change
}

/// Adds an active change with the listed done tasks and a passing verifier.
fn active_change(repo: &SyncRepo, tasks: &[(u32, &str)]) -> ChangeTree {
    let change = repo.add_active_change(FOLDER, tasks);
    repo.write(&change.path, "verify.cjs", "process.exit(0)\n");
    repo.commit_all(&change.path, "add the verifier");
    change
}

/// Proves the archived row with one commit and verify on.
///
/// Covers: rust-sync/progress-lines
#[test]
fn archived_one_commit_reports_its_verify() {
    let repo = SyncRepo::new("sync-progress-archived-one");
    let change = archived_change(&repo, VERIFY);
    repo.main_file("other.txt", "other\n", "main adds other");

    let (result, lines) = sync(&change, SyncKind::Archived, options(true));

    assert!(
        matches!(result, Ok(SyncOutcome::Synced { .. })),
        "{result:?}"
    );
    assert_eq!(
        lines,
        vec![format!(
            "main has 1 new commit; merging into osq/{FOLDER} and running verify: {VERIFY}"
        )]
    );
}

/// Proves the archived row with two commits.
///
/// Covers: rust-sync/progress-lines
#[test]
fn archived_two_commits_use_the_plural() {
    let repo = SyncRepo::new("sync-progress-archived-two");
    let change = archived_change(&repo, VERIFY);
    repo.main_file("other.txt", "other\n", "main adds other");
    repo.main_file("another.txt", "another\n", "main adds another");

    let (result, lines) = sync(&change, SyncKind::Archived, options(true));

    assert!(
        matches!(result, Ok(SyncOutcome::Synced { .. })),
        "{result:?}"
    );
    assert_eq!(
        lines,
        vec![format!(
            "main has 2 new commits; merging into osq/{FOLDER} and running verify: {VERIFY}"
        )]
    );
}

/// Proves the archived row with verify off.
///
/// Covers: rust-sync/progress-lines
#[test]
fn archived_verify_off_has_no_suffix() {
    let repo = SyncRepo::new("sync-progress-archived-off");
    let change = archived_change(&repo, VERIFY);
    repo.main_file("other.txt", "other\n", "main adds other");

    let (result, lines) = sync(&change, SyncKind::Archived, options(false));

    assert!(
        matches!(result, Ok(SyncOutcome::Synced { .. })),
        "{result:?}"
    );
    assert_eq!(
        lines,
        vec![format!("main has 1 new commit; merging into osq/{FOLDER}")]
    );
}

/// Proves an archived change whose proposal has no verify gets no suffix.
///
/// Covers: rust-sync/progress-lines
#[test]
fn archived_without_a_verify_has_no_suffix() {
    let repo = SyncRepo::new("sync-progress-archived-empty");
    let change = archived_change(&repo, "");
    repo.main_file("other.txt", "other\n", "main adds other");

    let (result, lines) = sync(&change, SyncKind::Archived, options(true));

    assert!(
        matches!(result, Ok(SyncOutcome::Synced { .. })),
        "{result:?}"
    );
    assert_eq!(
        lines,
        vec![format!("main has 1 new commit; merging into osq/{FOLDER}")]
    );
}

/// Proves the active row with one picked task.
///
/// Covers: rust-sync/progress-lines
#[test]
fn active_one_task_reports_its_id() {
    let repo = SyncRepo::new("sync-progress-active-one");
    let change = active_change(&repo, &[(1, VERIFY)]);
    repo.main_file("other.txt", "other\n", "main adds other");

    let (result, lines) = sync(&change, SyncKind::Active, options(true));

    assert!(
        matches!(result, Ok(SyncOutcome::Synced { .. })),
        "{result:?}"
    );
    assert_eq!(
        lines,
        vec![format!(
            "main has 1 new commit; merging into osq/{FOLDER} and re-running verify for tasks 1"
        )]
    );
}

/// Proves that several picked task ids are joined in order.
///
/// Covers: rust-sync/progress-lines
#[test]
fn active_tasks_are_joined_in_order() {
    let repo = SyncRepo::new("sync-progress-active-two");
    let change = active_change(&repo, &[(2, VERIFY), (1, VERIFY)]);
    repo.main_file("other.txt", "other\n", "main adds other");

    let (result, lines) = sync(&change, SyncKind::Active, options(true));

    assert!(
        matches!(result, Ok(SyncOutcome::Synced { .. })),
        "{result:?}"
    );
    assert_eq!(
        lines,
        vec![format!(
            "main has 1 new commit; merging into osq/{FOLDER} and re-running verify for tasks 1, 2"
        )]
    );
}

/// Proves an active change with no picked tasks gets no suffix.
///
/// Covers: rust-sync/progress-lines
#[test]
fn active_without_tasks_has_no_suffix() {
    let repo = SyncRepo::new("sync-progress-active-none");
    let change = active_change(&repo, &[]);
    repo.main_file("other.txt", "other\n", "main adds other");

    let (result, lines) = sync(&change, SyncKind::Active, options(true));

    assert!(
        matches!(result, Ok(SyncOutcome::Synced { .. })),
        "{result:?}"
    );
    assert_eq!(
        lines,
        vec![format!("main has 1 new commit; merging into osq/{FOLDER}")]
    );
}

/// Proves the already merged row reports nothing.
///
/// Covers: rust-sync/progress-lines
#[test]
fn already_merged_reports_nothing() {
    let repo = SyncRepo::new("sync-progress-already");
    let change = archived_change(&repo, VERIFY);

    let (result, lines) = sync(&change, SyncKind::Archived, options(true));

    assert_eq!(result, Ok(SyncOutcome::AlreadySynced));
    assert!(lines.is_empty(), "{lines:?}");
}

/// Proves a conflict still reports the line before it stops.
///
/// Covers: rust-sync/reported-before-a-stop
#[test]
fn conflict_reports_before_stopping() {
    let repo = SyncRepo::new("sync-progress-conflict");
    let change = archived_change(&repo, VERIFY);
    repo.main_file("src/one.txt", "main\n", "main edits one");

    let (result, lines) = sync(&change, SyncKind::Archived, options(true));

    assert_eq!(
        result,
        Err(SyncStop {
            reason: SyncStopReason::SyncConflict,
            message: format!(
                "{FOLDER}: src/one.txt conflict with main; run osq plan 001, and approving the revised plan reopens the tasks that own those files and every task after them"
            ),
            conflicts: vec!["src/one.txt".to_owned()],
        })
    );
    assert_eq!(
        lines,
        vec![format!(
            "main has 1 new commit; merging into osq/{FOLDER} and running verify: {VERIFY}"
        )]
    );
}
