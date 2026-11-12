//! Proves the retry feature's conflict reaction reopens the tasks a conflict touches.

mod conflict_support;
mod support;

use std::collections::BTreeMap;
use std::path::Path;

use osq_core::event::{Event, FailureReason, RegressionReason};
use osq_kernel_storage::{read_done_scope, task_scope_hash, write_done_marker};
use osq_kernel_vcs::GitVcs;
use support::{tree, write};

use conflict_support::{ConflictRepo, build, event, event_lines, git, react, run_tree};

/// The branch every scratch worktree checks out.
const BRANCH: &str = "osq/001-a";

/// One row of "Owned conflicts reopen the owning tasks".
struct Row {
    /// The row's scratch folder name.
    name: &'static str,
    /// The files the branch and `main` both change.
    files: &'static [&'static str],
    /// The row's done tasks.
    done: &'static [&'static str],
    /// The tasks the reaction reopens.
    reopened: &'static [&'static str],
    /// The done tasks before the first owning task.
    kept: &'static [&'static str],
}

/// Every row of "Owned conflicts reopen the owning tasks".
const ROWS: [Row; 4] = [
    Row {
        name: "beta",
        files: &["src/beta.txt"],
        done: &["1", "2", "3"],
        reopened: &["2", "3"],
        kept: &["1"],
    },
    Row {
        name: "gamma",
        files: &["src/gamma.txt"],
        done: &["1", "2", "3"],
        reopened: &["3"],
        kept: &["1", "2"],
    },
    Row {
        name: "alpha-gamma",
        files: &["src/alpha.txt", "src/gamma.txt"],
        done: &["1", "2", "3"],
        reopened: &["1", "2", "3"],
        kept: &[],
    },
    Row {
        name: "beta-one-done",
        files: &["src/beta.txt"],
        done: &["1"],
        reopened: &[],
        kept: &["1"],
    },
];

/// The done markers under one change folder, keyed relative to it.
fn done_files(change: &Path) -> BTreeMap<String, Vec<u8>> {
    tree(change)
        .into_iter()
        .filter(|(path, _)| path.starts_with(".run/done/"))
        .collect()
}

/// Builds one row's repository with the row's files changed on both sides.
fn build_row(row: &Row) -> ConflictRepo {
    let branch: Vec<(&str, &str)> = row.files.iter().map(|file| (*file, "branch\n")).collect();
    let main: Vec<(&str, &str)> = row.files.iter().map(|file| (*file, "main\n")).collect();
    build(
        "retry_conflict_reopen",
        row.name,
        &branch,
        &main,
        row.done,
        true,
    )
}

/// Proves an owned conflict syncs and reopens from the owning task on.
///
/// Covers: rust-retry/owned-conflicts-reopen-the-owning-tasks
#[test]
fn owned_conflicts_reopen_the_owning_tasks() {
    for row in &ROWS {
        let project = build_row(row);
        let envelope = event("main", row.files);
        let output =
            react(&project, &envelope).unwrap_or_else(|error| panic!("{}: {error}", row.name));
        assert_eq!(output.text, "", "{}: first output", row.name);
        assert_merged(row, &project);
        assert_reopened(row, &project);
        assert_kept(row, &project);
        assert!(
            !project.change.join(".run/regressed").exists(),
            "{}: no planning stop",
            row.name
        );
        assert_commit_recorded(&project);
        let tip = git(&project.repo, &["rev-parse", BRANCH]);
        let after_first = run_tree(&project.change);
        let output = react(&project, &envelope)
            .unwrap_or_else(|error| panic!("{}: second delivery: {error}", row.name));
        assert_eq!(output.text, "", "{}: second output", row.name);
        assert_eq!(
            git(&project.repo, &["rev-parse", BRANCH]),
            tip,
            "{}: second tip",
            row.name
        );
        assert_eq!(
            run_tree(&project.change),
            after_first,
            "{}: second delivery",
            row.name
        );
    }
}

/// Asserts the sync commit is a merge of `main` whose tree takes `main`'s files.
fn assert_merged(row: &Row, project: &ConflictRepo) {
    let subject = git(&project.repo, &["log", "-1", "--format=%s", BRANCH]);
    assert_eq!(
        subject.trim(),
        "osq: 001 sync main",
        "{}: subject",
        row.name
    );
    let main = git(&project.repo, &["rev-parse", "main"]);
    let second = git(&project.repo, &["rev-parse", &format!("{BRANCH}^2")]);
    assert_eq!(second.trim(), main.trim(), "{}: second parent", row.name);
    for file in row.files {
        let spec = format!("{BRANCH}:{file}");
        let content = git(&project.repo, &["show", &spec]);
        assert_eq!(content, "main\n", "{}: {file}", row.name);
    }
}

/// Asserts the sync commit reached the checkout's tree record.
fn assert_commit_recorded(project: &ConflictRepo) {
    let path = GitVcs::new(&project.worktree)
        .tree_record_path()
        .expect("the tree record path resolves")
        .expect("the repository has a common directory");
    let text = std::fs::read_to_string(&path).expect("the tree record reads");
    let root = project.worktree.display().to_string();
    let line = text
        .lines()
        .find(|line| line.contains("\"op\":\"commit\""))
        .expect("the sync records its commit");
    assert!(
        line.contains(&root),
        "the commit record names the worktree: {line}"
    );
}

/// Asserts each reopened task's marker moved and its stream holds one retry.
fn assert_reopened(row: &Row, project: &ConflictRepo) {
    for task in row.reopened {
        assert!(
            project
                .change
                .join(".run/done")
                .join(format!("{task}.1"))
                .exists(),
            "{}: task {task} is reopened",
            row.name
        );
        assert!(
            !project.change.join(".run/done").join(task).exists(),
            "{}: task {task} has no active done marker",
            row.name
        );
        let lines = event_lines(&project.change, task);
        assert_eq!(lines.len(), 1, "{}: task {task} has one event", row.name);
        match &lines[0].event {
            Event::Retry(data) => {
                assert_eq!(data.target, *task, "{}: task {task} target", row.name);
                assert_eq!(
                    data.reason,
                    FailureReason::SyncConflict,
                    "{}: task {task} reason",
                    row.name
                );
                assert_eq!(data.attempt, 2, "{}: task {task} attempt", row.name);
                assert_eq!(data.automatic, None, "{}: task {task} automatic", row.name);
            }
            other => panic!("{}: task {task}: expected a retry, got {other:?}", row.name),
        }
    }
}

/// Asserts each kept task keeps its done marker and has no event file.
fn assert_kept(row: &Row, project: &ConflictRepo) {
    for task in row.kept {
        assert!(
            project.change.join(".run/done").join(task).exists(),
            "{}: task {task} is kept",
            row.name
        );
        assert!(
            !project
                .change
                .join(".run/events")
                .join(format!("{task}.jsonl"))
                .exists(),
            "{}: task {task} has no event file",
            row.name
        );
    }
}

/// A row no held test shares, so parallel tests never clobber its scratch root.
fn fresh_row(name: &'static str) -> Row {
    Row {
        name,
        files: &["src/beta.txt"],
        done: &["1", "2", "3"],
        reopened: &["2", "3"],
        kept: &["1"],
    }
}

/// Proves a reopened marker keeps the bytes it had and counts earlier attempts.
///
/// Covers: rust-retry/owned-conflicts-reopen-the-owning-tasks
#[test]
fn reopened_markers_are_retained() {
    let row = fresh_row("retain-beta");
    let project = build_row(&row);
    let done = done_files(&project.change);
    react(&project, &event("main", row.files)).expect("the conflict reopens");
    let moved = done_files(&project.change);
    assert_eq!(
        moved.get(".run/done/2.1"),
        done.get(".run/done/2"),
        "task 2 keeps its bytes"
    );
    assert_eq!(
        moved.get(".run/done/3.1"),
        done.get(".run/done/3"),
        "task 3 keeps its bytes"
    );
}

/// Proves the retained ordinal is one more than every earlier attempt.
///
/// Covers: rust-retry/owned-conflicts-reopen-the-owning-tasks
#[test]
fn retained_ordinals_count_every_earlier_attempt() {
    let row = fresh_row("ordinal-beta");
    let project = build_row(&row);
    write(&project.change, ".run/dead/2.4.md", "");
    write(&project.change, ".run/regressed/2.2.md", "");
    write(&project.change, ".run/done/2.3", "");
    write(&project.change, ".run/dead/2.x.md", "");
    write(&project.change, ".run/dead/4.9.md", "");
    git(&project.worktree, &["add", "-A"]);
    git(
        &project.worktree,
        &["commit", "-q", "-m", "earlier attempts"],
    );
    react(&project, &event("main", row.files)).expect("the conflict reopens");
    assert!(
        project.change.join(".run/done/2.5").exists(),
        "the ordinal is one more than the highest earlier attempt"
    );
}

/// Proves a kept done marker is refreshed when the sync changes its scope.
///
/// Covers: rust-retry/owned-conflicts-reopen-the-owning-tasks
#[test]
fn kept_done_markers_are_refreshed() {
    let project = build(
        "retry_conflict_reopen",
        "refresh-alpha",
        &[("src/beta.txt", "branch\n")],
        &[
            ("src/alpha.txt", "main-alpha\n"),
            ("src/beta.txt", "main\n"),
        ],
        &["2", "3"],
        true,
    );
    let scope = vec![String::from("src/alpha.txt")];
    let before = task_scope_hash(&project.worktree, &scope);
    write_done_marker(&project.change, "1", &before, "2026-10-22T10:00:00.000Z")
        .expect("the done marker writes");
    git(&project.worktree, &["add", "-A"]);
    git(&project.worktree, &["commit", "-q", "-m", "task 1 done"]);
    react(&project, &event("main", &["src/beta.txt"])).expect("the conflict reopens");
    assert!(
        project.change.join(".run/done/1").exists(),
        "task 1 is kept"
    );
    let recorded = read_done_scope(&project.change, "1").expect("the kept marker reads");
    let after = task_scope_hash(&project.worktree, &scope);
    assert_ne!(recorded.scope_hash, before.hash, "the marker is refreshed");
    assert_eq!(
        recorded.scope_hash, after.hash,
        "the marker records the merged scope"
    );
}

/// Proves a stop the sync gives is recorded and reopens nothing.
///
/// Covers: rust-retry/owned-conflicts-reopen-the-owning-tasks
#[test]
fn a_sync_stop_is_recorded_and_reopens_nothing() {
    let row = fresh_row("sync-stop-beta");
    let project = build_row(&row);
    write(
        &project.repo,
        "osq.toml",
        "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\nprepare = \"false\"\n",
    );
    let done = done_files(&project.change);
    let tip = git(&project.repo, &["rev-parse", BRANCH]);
    let output = react(&project, &event("main", row.files)).expect("the stop is not a failure");
    assert_eq!(output.text, "", "output");
    assert_eq!(done_files(&project.change), done, "no task reopens");
    assert_eq!(
        git(&project.repo, &["rev-parse", BRANCH]),
        tip,
        "the branch keeps its tip"
    );
    let marker = std::fs::read_to_string(project.change.join(".run/regressed/change.md"))
        .expect("the stop marker reads");
    assert!(
        marker.starts_with("---\nreason: sync_failed\n---\nprepare failed in worktree "),
        "the marker names the sync's reason: {marker}"
    );
    let lines = event_lines(&project.change, "change");
    assert_eq!(lines.len(), 1, "one stop event");
    match &lines[0].event {
        Event::Regressed(data) => {
            assert_eq!(
                data.task.as_deref(),
                Some("change"),
                "the stop names the change"
            );
            assert_eq!(
                data.reason,
                Some(RegressionReason::SyncFailed),
                "the event carries the sync's reason"
            );
            assert_eq!(
                data.output.as_deref(),
                marker
                    .strip_prefix("---\nreason: sync_failed\n---\n")
                    .and_then(|message| message.strip_suffix('\n')),
                "the event carries the sync's message"
            );
        }
        other => panic!("expected a regressed event, got {other:?}"),
    }
    assert!(
        !project.change.join(".run/events/2.jsonl").exists(),
        "no retry event"
    );
}
