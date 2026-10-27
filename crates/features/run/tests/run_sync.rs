//! Proves a worktree run syncs the default branch before a task it starts.

mod support;
mod worktree_support;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use osq_core::event::{
    Envelope, Event, FailureReason, RegressionReason, RetryData, event_line, parse_event_line,
};

use support::{FOLDER, TASK};
use worktree_support::Repo;

/// The change folder's path in the worktree.
const CHANGE: &str = "openspec/changes/001-a";

/// Proves "Sync before the first task".
///
/// Covers: rust-run/sync-before-the-first-task
#[test]
fn sync_before_the_first_task() {
    let repo = worktree_support::build("sync-first");
    worktree_support::mode(&repo, "done");
    move_main(&repo, None);
    let output = worktree_support::run(&repo, &[FOLDER, TASK]).expect("the run succeeds");
    assert_eq!(output.text, "Task 1 of 001-a done\n", "the ending");
    assert!(
        repo.worktree.join("src/other.txt").is_file(),
        "the worktree holds the default branch's file"
    );
    assert_eq!(
        &subjects(&repo)[1..],
        ["osq: 001 sync main", "osq: 001 task 1 verified"],
        "the commits after the approval"
    );
}

/// One row of "Sync by attempt": whether task 2 has a retry event.
type AttemptRow = (&'static str, bool, bool);

/// Proves every row of "Sync by attempt".
///
/// Covers: rust-run/sync-by-attempt
#[test]
fn sync_by_attempt() {
    let rows: [AttemptRow; 2] = [("no-events", false, false), ("retry-event", true, true)];
    for (name, retry, synced) in rows {
        let repo = worktree_support::build(&format!("sync-attempt-{name}"));
        second_task(&repo, retry);
        move_main(&repo, None);
        use_task_pi(&repo, "2");
        worktree_support::mode(&repo, "done");
        let output = worktree_support::run(&repo, &[FOLDER, "2"]).expect("the run succeeds");
        assert_eq!(output.text, "Task 2 of 001-a done\n", "{name}: the ending");
        assert_eq!(
            repo.worktree.join("src/other.txt").is_file(),
            synced,
            "{name}: the worktree's default-branch file"
        );
        let subjects = subjects(&repo);
        let sync = subjects
            .iter()
            .position(|subject| subject == "osq: 001 sync main");
        let task = subjects
            .iter()
            .position(|subject| subject == "osq: 001 task 2 verified")
            .expect("task two committed");
        if synced {
            assert!(
                sync.is_some_and(|index| index < task),
                "{name}: the sync commit comes before the task's: {subjects:?}"
            );
        } else {
            assert_eq!(sync, None, "{name}: no sync commit: {subjects:?}");
        }
    }
}

/// Proves "Sync stop halts the run".
///
/// Covers: rust-run/sync-stop-halts-the-run
#[test]
fn sync_stop_halts_the_run() {
    let repo = worktree_support::build("sync-stop");
    worktree_support::mode(&repo, "done");
    support::write(&repo.worktree, "src/keep.txt", "branch\n");
    commit(&repo.worktree, "the branch keeps its file");
    let before = worktree_support::tip(&repo.checkout, "osq/001-a");
    support::write(&repo.checkout, "src/keep.txt", "main\n");
    commit(&repo.checkout, "the default branch changes the file");

    let error = worktree_support::run(&repo, &[FOLDER, TASK]).expect_err("the sync conflicts");
    assert_eq!(
        error.to_string(),
        "run failed: spec 001 halted (sync_conflict)",
        "the ending"
    );
    let marker = support::read_text(
        &repo.worktree,
        &format!("{CHANGE}/.run/regressed/change.md"),
    );
    assert!(
        marker.starts_with("---\nreason: sync_conflict\n---\n"),
        "the marker's frontmatter: {marker}"
    );
    assert!(
        marker.contains("src/keep.txt"),
        "the marker's detail: {marker}"
    );
    match last_change_event(&repo) {
        Event::Regressed(data) => {
            assert_eq!(data.task.as_deref(), Some("change"), "the task");
            assert_eq!(
                data.reason,
                Some(RegressionReason::SyncConflict),
                "the reason"
            );
        }
        other => panic!("expected a regressed event, got {other:?}"),
    }
    assert!(!started(&repo), "the task did not start");
    assert_eq!(
        worktree_support::tip(&repo.checkout, "osq/001-a"),
        before,
        "the branch keeps its own tip"
    );
}

/// One row of "Stacked dependent waits for its dependency".
type StackedRow = (&'static str, bool, bool);

/// Proves every row of "Stacked dependent waits for its dependency".
///
/// Covers: rust-run/stacked-dependent-waits-for-its-dependency
#[test]
fn stacked_dependent_waits_for_its_dependency() {
    let rows: [StackedRow; 2] = [("not-archived", false, false), ("archived", true, true)];
    for (name, archived, synced) in rows {
        let repo = worktree_support::build(&format!("sync-stacked-{name}"));
        support::write(
            &repo.worktree,
            &format!("{CHANGE}/.run/stacked-on"),
            "000-base sha256:0\n",
        );
        commit(&repo.worktree, "stack the change");
        let extra = archived.then_some("openspec/changes/archive/000-base/proposal.md");
        move_main(&repo, extra);
        worktree_support::mode(&repo, "done");
        let output = worktree_support::run(&repo, &[FOLDER, TASK]).expect("the run succeeds");
        assert_eq!(output.text, "Task 1 of 001-a done\n", "{name}: the ending");
        assert_eq!(
            repo.worktree.join("src/other.txt").is_file(),
            synced,
            "{name}: the worktree's default-branch file"
        );
        let subjects = subjects(&repo);
        assert_eq!(
            subjects
                .iter()
                .any(|subject| subject == "osq: 001 sync main"),
            synced,
            "{name}: the sync commit: {subjects:?}"
        );
    }
}

/// Writes another task, its done marker and a committed file, with a retry
/// event when `retry` is set.
fn second_task(repo: &Repo, retry: bool) {
    let first = support::read_text(&repo.worktree, &format!("{CHANGE}/tasks/1.md"));
    support::write(
        &repo.worktree,
        &format!("{CHANGE}/tasks/2.md"),
        first.replace("verify_starts: red", "verify_starts: any"),
    );
    support::write(
        &repo.worktree,
        &format!("{CHANGE}/.run/done/1"),
        "2026-01-01T00:00:00.000Z\n",
    );
    support::write(&repo.worktree, "src/a.txt", "a\n");
    if retry {
        support::write(
            &repo.worktree,
            &format!("{CHANGE}/.run/events/2.jsonl"),
            retry_line(),
        );
    }
    support::write_seal(&repo.worktree);
    commit(&repo.worktree, "add the second task");
}

/// A `retry` event line for task 2's second attempt, written with core's writer.
fn retry_line() -> String {
    let envelope = Envelope {
        timestamp: "2026-01-01T00:00:00.000Z".to_owned(),
        event: Event::Retry(RetryData {
            target: "2".to_owned(),
            reason: FailureReason::VerifyRed,
            attempt: 2,
            automatic: None,
        }),
    };
    format!("{}\n", event_line(&envelope))
}

/// Writes and commits the default branch's move in the checkout.
fn move_main(repo: &Repo, extra: Option<&str>) {
    support::write(&repo.checkout, "src/other.txt", "main\n");
    if let Some(path) = extra {
        support::write(&repo.checkout, path, "x\n");
    }
    commit(&repo.checkout, "the default branch moves");
}

/// Points the checkout's config at a pi that keeps task 2's result.
fn use_task_pi(repo: &Repo, task: &str) {
    let wrapper = repo.checkout.join("sync-pi.sh");
    let fake = support::fixture("fake-pi").join("run.sh");
    let script = format!(
        "#!/bin/sh\nsh \"{}\" \"$@\"\nstatus=$?\nif [ \"$status\" -eq 0 ]; then cp openspec/changes/001-a/.run/results/1.md openspec/changes/001-a/.run/results/{task}.md; fi\nexit \"$status\"\n",
        fake.display()
    );
    fs::write(&wrapper, script).expect("the wrapper is written");
    let mut permissions = fs::metadata(&wrapper)
        .expect("the wrapper is written")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&wrapper, permissions).expect("the wrapper is executable");
    let config = format!(
        "[executor]\nharness = \"pi\"\nmodel = \"test-model\"\n\n[pi]\nbin = \"{}\"\n\n[vcs]\nenabled = true\nauthor = \"Osq Bot <bot@example.com>\"\n",
        wrapper.display()
    );
    support::write(&repo.checkout, "osq.toml", config);
}

/// Commits everything in `root` with one message.
fn commit(root: &std::path::Path, message: &str) {
    worktree_support::git(root, &["add", "-A"]);
    worktree_support::git(root, &["commit", "-q", "-m", message]);
}

/// The branch's commit subjects after the fixture's two main commits.
fn subjects(repo: &Repo) -> Vec<String> {
    worktree_support::git(
        &repo.checkout,
        &["log", "--reverse", "--format=%s", "main..osq/001-a"],
    )
    .lines()
    .map(str::to_owned)
    .collect()
}

/// The last parsed event of the change's event stream.
fn last_change_event(repo: &Repo) -> Event {
    let text = support::read_text(
        &repo.worktree,
        &format!("{CHANGE}/.run/events/change.jsonl"),
    );
    let line = text
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .expect("the change stream has a line");
    parse_event_line(line.trim())
        .expect("the last change event parses")
        .event
}

/// Whether the task's event stream holds a `started` event.
fn started(repo: &Repo) -> bool {
    let path = repo.worktree.join(CHANGE).join(".run/events/1.jsonl");
    fs::read_to_string(path).is_ok_and(|text| {
        text.lines()
            .filter_map(|line| parse_event_line(line.trim()).ok())
            .any(|envelope| matches!(envelope.event, Event::Started(_)))
    })
}
