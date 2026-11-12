//! Proves the retry feature's conflict reaction stops conflicts no task owns.

mod conflict_support;
mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use osq_core::event::{Event, RegressedData, RegressionReason};
use osq_core::{Envelope, Feature, FeatureError, Output, Reaction};
use osq_feature_retry::RetryFeature;
use support::{scratch, tree, write};

use conflict_support::{ConflictRepo, build, event, event_lines, git, git_ok, react, run_tree};

/// The branch every scratch worktree checks out.
const BRANCH: &str = "osq/001-a";

/// One edit a wait row makes before reacting.
#[derive(Clone, Copy)]
enum Edit {
    /// No edit, so the event's branch is the only reason to pass it over.
    None,
    /// A change-level regression marker that already holds the change.
    Regressed,
    /// The checkout's `osq.toml` with git turned off, uncommitted.
    GitOff,
}

/// One row of "Conflicts that wait or are gone".
struct WaitRow {
    /// The row's scratch folder name.
    name: &'static str,
    /// The branch the event names.
    against: &'static str,
    /// Whether `main` receives its last commit.
    main_commits: bool,
    /// The edit the row makes before reacting.
    edit: Edit,
}

/// Every row of "Conflicts that wait or are gone".
const WAIT_ROWS: [WaitRow; 4] = [
    WaitRow {
        name: "other-branch",
        against: "osq/000-other",
        main_commits: true,
        edit: Edit::None,
    },
    WaitRow {
        name: "no-main-commit",
        against: "main",
        main_commits: false,
        edit: Edit::None,
    },
    WaitRow {
        name: "already-regressed",
        against: "main",
        main_commits: true,
        edit: Edit::Regressed,
    },
    WaitRow {
        name: "git-off",
        against: "main",
        main_commits: true,
        edit: Edit::GitOff,
    },
];

/// The done markers under one change folder, keyed relative to it.
fn done_files(change: &Path) -> BTreeMap<String, Vec<u8>> {
    tree(change)
        .into_iter()
        .filter(|(path, _)| path.starts_with(".run/done/"))
        .collect()
}

/// The `regressed` event a planning stop records.
fn expected_stop(message: &str) -> RegressedData {
    RegressedData {
        task: Some("change".to_owned()),
        exit_code: None,
        duration: None,
        command: None,
        differing_paths: None,
        missing_paths: None,
        reason: Some(RegressionReason::SyncConflict),
        attribution: None,
        recorded_hash: None,
        current_hash: None,
        recorded_resolver: None,
        current_resolver: None,
        output: Some(message.to_owned()),
        timed_out: None,
        verification_passed: None,
    }
}

/// Proves an unowned or in-change conflict records the planning stop once.
///
/// Covers: rust-retry/conflicts-no-task-owns-stop-the-change-for-planning
#[test]
fn conflicts_no_task_owns_stop_the_change_for_planning() {
    let rows = [
        (
            "delta",
            "src/delta.txt",
            "001-a: src/delta.txt conflict with main, and no task's scope holds them; run osq plan 001 so a task owns each file, then approve the revised plan",
        ),
        (
            "notes",
            "openspec/changes/001-a/notes.md",
            "001-a: openspec/changes/001-a/notes.md conflict with main, and no task's scope holds them; run osq plan 001 so a task owns each file, then approve the revised plan",
        ),
    ];
    for (name, file, message) in rows {
        let project = build(
            "retry_conflict",
            &format!("unowned-{name}"),
            &[(file, "branch\n")],
            &[(file, "main\n")],
            &["1", "2", "3"],
            true,
        );
        let tip = git(&project.repo, &["rev-parse", BRANCH]);
        let done = done_files(&project.change);
        let envelope = event("main", &[file]);
        let output = react(&project, &envelope).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(output.text, "", "{name}: first output");
        assert_eq!(
            git(&project.repo, &["rev-parse", BRANCH]),
            tip,
            "{name}: branch tip"
        );
        assert!(
            !git_ok(
                &project.worktree,
                &["rev-parse", "--verify", "-q", "MERGE_HEAD"]
            ),
            "{name}: no merge is in progress"
        );
        assert_eq!(done_files(&project.change), done, "{name}: done markers");
        let marker = fs::read_to_string(project.change.join(".run/regressed/change.md"))
            .expect("the stop marker reads");
        assert_eq!(
            marker,
            format!("---\nreason: sync_conflict\n---\n{message}\n"),
            "{name}: marker"
        );
        let lines = event_lines(&project.change, "change");
        assert_eq!(lines.len(), 1, "{name}: one stop event");
        match &lines[0].event {
            Event::Regressed(data) => {
                assert_eq!(data, &expected_stop(message), "{name}: event");
            }
            other => panic!("{name}: expected a regressed event, got {other:?}"),
        }
        let after_first = run_tree(&project.change);
        let output = react(&project, &envelope).expect("the second delivery is passed over");
        assert_eq!(output.text, "", "{name}: second output");
        assert_eq!(
            run_tree(&project.change),
            after_first,
            "{name}: second delivery"
        );
        assert_eq!(
            git(&project.repo, &["rev-parse", BRANCH]),
            tip,
            "{name}: second tip"
        );
    }
}

/// Proves a waiting or already-gone conflict changes nothing.
///
/// Covers: rust-retry/conflicts-that-wait-or-are-gone
#[test]
fn conflicts_that_wait_or_are_gone() {
    for row in &WAIT_ROWS {
        let project = build(
            "retry_conflict",
            &format!("wait-{}", row.name),
            &[("src/beta.txt", "branch\n")],
            &[("src/beta.txt", "main\n")],
            &["1", "2", "3"],
            row.main_commits,
        );
        apply(row, &project);
        let tip = git(&project.repo, &["rev-parse", BRANCH]);
        let before = run_tree(&project.change);
        let envelope = event(row.against, &["src/beta.txt"]);
        let output =
            react(&project, &envelope).unwrap_or_else(|error| panic!("{}: {error}", row.name));
        assert_eq!(output.text, "", "{}: output", row.name);
        assert_eq!(
            git(&project.repo, &["rev-parse", BRANCH]),
            tip,
            "{}: branch tip",
            row.name
        );
        assert_eq!(run_tree(&project.change), before, "{}: .run", row.name);
    }
}

/// Makes one wait row's edit.
fn apply(row: &WaitRow, project: &ConflictRepo) {
    match row.edit {
        Edit::None => {}
        Edit::Regressed => write(
            &project.change,
            ".run/regressed/change.md",
            "---\nreason: verify_red\n---\nred\n",
        ),
        Edit::GitOff => write(&project.repo, "osq.toml", "[vcs]\nenabled = false\n"),
    }
}

/// Proves a change in the checkout is never handled as a worktree conflict.
///
/// Covers: rust-retry/checkout-changes-are-passed-over
#[test]
fn checkout_changes_are_passed_over() {
    let plain = scratch("retry_conflict", "checkout-no-git");
    let change = plain.join("openspec/changes/001-a");
    write(&change, "proposal.md", "# 001 a\n");
    let before = tree(&plain);
    let output = react_at(&plain, &change, &event("main", &["src/a.txt"]))
        .expect("the non-git checkout is passed over");
    assert_eq!(output.text, "", "non-git: output");
    assert_eq!(tree(&plain), before, "non-git: every file is as it was");

    let checkout = scratch("retry_conflict", "checkout-git");
    git(&checkout, &["init", "-q", "-b", "main"]);
    write(
        &checkout,
        "osq.toml",
        "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n",
    );
    write(&checkout, "src/alpha.txt", "base\n");
    git(&checkout, &["add", "-A"]);
    git(&checkout, &["commit", "-q", "-m", "base"]);
    git(&checkout, &["checkout", "-q", "-b", BRANCH]);
    write(&checkout, "src/alpha.txt", "branch\n");
    git(&checkout, &["add", "-A"]);
    git(&checkout, &["commit", "-q", "-m", "branch"]);
    git(&checkout, &["checkout", "-q", "main"]);
    write(&checkout, "src/alpha.txt", "main\n");
    git(&checkout, &["add", "-A"]);
    git(&checkout, &["commit", "-q", "-m", "main"]);
    let change = checkout.join("openspec/changes/001-a");
    write(&change, "proposal.md", "# 001 a\n");
    let before = tree(&checkout);
    let output = react_at(&checkout, &change, &event("main", &["src/alpha.txt"]))
        .expect("the git checkout is passed over");
    assert_eq!(output.text, "", "git: output");
    assert_eq!(tree(&checkout), before, "git: every file is as it was");
}

/// Runs the retry feature's reaction for one change and event.
fn react_at(root: &Path, change: &Path, envelope: &Envelope) -> Result<Output, FeatureError> {
    RetryFeature.react(&Reaction::new(root, change, envelope))
}

/// Proves a conflict every path's task owns reaches the sync step.
///
/// Covers: rust-retry/owned-conflicts-reopen-the-owning-tasks
#[test]
fn owned_conflicts_are_left_for_the_sync() {
    let project = build(
        "retry_conflict",
        "owned-beta",
        &[("src/beta.txt", "branch\n")],
        &[("src/beta.txt", "main\n")],
        &["1", "2", "3"],
        true,
    );
    let output = react(&project, &event("main", &["src/beta.txt"]))
        .expect("the owned conflict is left for the sync");
    assert_eq!(output.text, "", "output");
    assert!(
        !project.change.join(".run/regressed/change.md").exists(),
        "no planning stop"
    );
}

/// Proves a change-folder path stops even when a task's scope holds it.
///
/// Covers: rust-retry/conflicts-no-task-owns-stop-the-change-for-planning
#[test]
fn conflicts_inside_the_change_folder_stop_even_when_owned() {
    let file = "openspec/changes/001-a/notes.md";
    let message = "001-a: openspec/changes/001-a/notes.md conflict with main, and no task's scope holds them; run osq plan 001 so a task owns each file, then approve the revised plan";
    let project = build(
        "retry_conflict",
        "owned-notes",
        &[(file, "branch\n")],
        &[(file, "main\n")],
        &["1", "2", "3"],
        true,
    );
    write(
        &project.change,
        "tasks/4.md",
        format!("---\ntitle: Task 4\nverify: true\nscope:\n  - {file}\n---\n"),
    );
    let output = react(&project, &event("main", &[file])).expect("the folder path stops");
    assert_eq!(output.text, "", "output");
    let marker = fs::read_to_string(project.change.join(".run/regressed/change.md"))
        .expect("the stop marker reads");
    assert_eq!(
        marker,
        format!("---\nreason: sync_conflict\n---\n{message}\n")
    );
}
