//! Proves the stderr lines `sync` reports and `message` names.

mod support;

use osq_core::FeatureError;
use support::{ChangeTree, LandRepo, run_args};

/// The archived change every row runs.
const FOLDER: &str = "001-orders";
/// The verify every change carries.
const VERIFY: &str = "node verify.cjs";

/// The progress line a sync past its checks reports.
fn progress() -> String {
    format!("main has 1 new commit; merging into osq/{FOLDER} and running verify: {VERIFY}")
}

/// Adds an archived change with one task, its proposal verify and a passing
/// verifier.
fn archived_change(repo: &LandRepo) -> ChangeTree {
    let proposal = format!("---\ntitle: A\nverify: \"{VERIFY}\"\n---\n## Verify\n\nx\n");
    let task = format!(
        "---\ntitle: Task 1\nverify: \"{VERIFY}\"\nscope:\n  - src/one.txt\n---\n## Acceptance\n\n- [ ] Task 1 works.\n"
    );
    let change = repo.add_change_with(
        FOLDER,
        &[
            ("proposal.md", proposal.as_bytes()),
            ("tasks/1.md", task.as_bytes()),
            (".run/done/1", b"---\n---\n"),
        ],
    );
    repo.write(&change.path, "verify.cjs", "process.exit(0)\n");
    repo.commit_all(&change.path, "add the verifier");
    change
}

/// Proves every row of "Sync and message on stderr".
///
/// Covers: rust-land/sync-and-message-on-stderr
#[test]
fn sync_and_message_on_stderr() {
    let synced = LandRepo::new("command-stderr-synced");
    archived_change(&synced);
    synced.main_file("other.txt", "other\n", "main adds other");
    let output = run_args(synced.checkout(), "sync", &["001"]).expect("the sync succeeds");
    assert_eq!(output.stderr, [progress()], "the sync reports progress");
    assert_eq!(
        output.text,
        format!("Synced osq/{FOLDER} with main\n"),
        "the sync's stdout is unchanged"
    );

    let current = LandRepo::new("command-stderr-current");
    archived_change(&current);
    let output = run_args(current.checkout(), "sync", &["001"]).expect("the sync is up to date");
    assert!(
        output.stderr.is_empty(),
        "an up-to-date sync reports nothing"
    );
    assert_eq!(
        output.text,
        format!("osq/{FOLDER} already has main\n"),
        "the up-to-date sync's stdout is unchanged"
    );

    let stopped = LandRepo::new("command-stderr-stopped");
    archived_change(&stopped);
    stopped.main_file("src/one.txt", "main\n", "main edits one");
    let error = run_args(stopped.checkout(), "sync", &["001"]).expect_err("the sync stops");
    assert_eq!(
        error.stderr(),
        [progress()],
        "the stopped sync keeps its reported line"
    );
    assert_eq!(
        error.to_string(),
        format!(
            "sync failed: {FOLDER}: src/one.txt conflict with main; run osq plan 001, and approving the revised plan reopens the tasks that own those files and every task after them"
        ),
        "the stopped sync's error is unchanged"
    );
    assert!(
        matches!(error, FeatureError::Failed { .. }),
        "the stopped sync fails"
    );

    let message = LandRepo::new("command-stderr-message");
    archived_change(&message);
    let head = message.branch_head(&format!("osq/{FOLDER}"));
    let output = run_args(message.checkout(), "message", &["001"]).expect("message succeeds");
    assert_eq!(
        output.stderr,
        [format!("Branch: osq/{FOLDER}")],
        "message names its branch"
    );
    assert_eq!(
        output.text,
        format!("osq: 001 orders\n\n\n\n\nOsq-Change: {FOLDER}\nOsq-Head: {head}\n"),
        "message's stdout is unchanged"
    );
}
