//! Proves the run feature records a reaped task dead and removes its lock.

mod support;
mod worktree_support;

use std::path::Path;

use osq_core::event::{DeadReason, Envelope, Event, EventKind, LockReapedData, parse_event_line};
use osq_core::{Feature, FeatureError, Output, Reaction};
use osq_feature_run::RunFeature;
use support::{FOLDER, TASK};

/// The change folder's path in a worktree.
const CHANGE: &str = "openspec/changes/001-a";
/// The timestamp every reaped event in these tests carries.
const TIMESTAMP: &str = "2026-11-05T10:05:00.000Z";
/// The start time every reaped lock in these tests records.
const STARTED_AT: i64 = 1_793_872_800_000;
/// The lock object rust-run writes for pid 4243 at `STARTED_AT`.
const LOCK: &str = "{\"pid\":4243,\"startedAt\":1793872800000}";
/// One `lock_reaped` event for task 1 at the fixed time.
fn reaped(reason: DeadReason, pid: u32) -> Envelope {
    Envelope {
        timestamp: TIMESTAMP.to_owned(),
        event: Event::LockReaped(LockReapedData {
            task: TASK.to_owned(),
            reason,
            pid,
            started_at: STARTED_AT,
        }),
    }
}
/// Runs the feature's reaction for one event on a project's change.
fn react(root: &Path, change: &Path, envelope: &Envelope) -> Result<Output, FeatureError> {
    RunFeature.react(&Reaction::new(root, change, envelope))
}
/// Writes task 1's running lock in `root`'s change folder.
fn write_lock(root: &Path, contents: &str) {
    support::write(
        root,
        &format!("openspec/changes/{FOLDER}/.run/running/{TASK}.pid"),
        contents,
    );
}
/// Whether task 1's running lock exists in `root`'s change folder.
fn lock_exists(root: &Path) -> bool {
    support::exists(
        root,
        &format!("openspec/changes/{FOLDER}/.run/running/{TASK}.pid"),
    )
}
/// The dead marker of task 1.
fn marker(root: &Path) -> String {
    support::read_text(
        root,
        &format!("openspec/changes/{FOLDER}/.run/dead/{TASK}.md"),
    )
}
/// The task's dead events, as task and reason.
fn dead_events(root: &Path) -> Vec<(String, DeadReason)> {
    support::read_text(
        root,
        &format!("openspec/changes/{FOLDER}/.run/events/{TASK}.jsonl"),
    )
    .lines()
    .filter(|line| !line.trim().is_empty())
    .filter_map(|line| parse_event_line(line).ok())
    .filter_map(|envelope| match envelope.event {
        Event::Dead(data) => Some((data.task, data.reason)),
        _ => None,
    })
    .collect()
}
/// The change folder's files, keyed relative to the change folder.
fn files(root: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    support::tree(root, &format!("openspec/changes/{FOLDER}"))
}
/// Proves the run feature reacts to `lock_reaped` alone.
///
/// Covers: rust-run/run-reacts-to-reaped-locks
#[test]
fn run_reacts_to_reaped_locks() {
    assert_eq!(RunFeature.reacts_to(), vec![EventKind::LockReaped]);
}

/// Proves every row of the "Reaped lock reaction" table.
///
/// Covers: rust-run/reaped-lock-reaction
#[test]
fn reaped_lock_reaction() {
    let root = support::repo("reaped-crashed");
    let change = support::change(&root);
    write_lock(&root, LOCK);
    let head = support::git(&root, &["rev-parse", "HEAD"]);
    let output = react(&root, &change, &reaped(DeadReason::Crashed, 4243)).expect("the death");
    assert_eq!(output.text, "", "the output is empty");
    assert_eq!(
        marker(&root),
        "---\nreason: crashed\npid: 4243\nstarted_at: 2026-11-05T10:00:00.000Z\nreaped_at: 2026-11-05T10:05:00.000Z\n---\nTask execution terminated by watcher reaper (crashed).\n",
        "the crashed marker"
    );
    assert_eq!(
        dead_events(&root),
        vec![(TASK.to_owned(), DeadReason::Crashed)],
        "the dead event"
    );
    assert!(!lock_exists(&root), "the lock is gone");
    assert_eq!(
        support::git(&root, &["rev-parse", "HEAD"]),
        head,
        "a checkout change makes no commit"
    );
    let root = support::repo("reaped-invalid");
    let change = support::change(&root);
    write_lock(&root, "not json");
    let output = react(&root, &change, &reaped(DeadReason::Timeout, 0)).expect("the death");
    assert_eq!(output.text, "", "the output is empty");
    assert_eq!(
        marker(&root),
        "---\nreason: timeout\npid: 0\nstarted_at: 2026-11-05T10:00:00.000Z\nreaped_at: 2026-11-05T10:05:00.000Z\n---\nTask execution terminated by watcher reaper (timeout).\n",
        "the timeout marker"
    );
    assert_eq!(
        dead_events(&root),
        vec![(TASK.to_owned(), DeadReason::Timeout)],
        "the dead event"
    );
    assert!(!lock_exists(&root), "the lock is gone");
    let root = support::repo("reaped-missing");
    let change = support::change(&root);
    let before = files(&root);
    let output = react(&root, &change, &reaped(DeadReason::Crashed, 4243)).expect("no death");
    assert_eq!(output.text, "", "the output is empty");
    assert_eq!(files(&root), before, "no file is written or removed");
    let root = support::repo("reaped-mismatch");
    let change = support::change(&root);
    write_lock(&root, "{\"pid\":4243,\"startedAt\":1}");
    let before = files(&root);
    let output = react(&root, &change, &reaped(DeadReason::Crashed, 4243)).expect("no death");
    assert_eq!(output.text, "", "the output is empty");
    assert_eq!(
        files(&root),
        before,
        "the lock stays and no death is written"
    );
    let root = support::repo("reaped-done");
    let change = support::change(&root);
    write_lock(&root, LOCK);
    support::write(
        &root,
        &format!("openspec/changes/{FOLDER}/.run/done/{TASK}"),
        "",
    );
    let before = files(&root);
    let output = react(&root, &change, &reaped(DeadReason::Crashed, 4243)).expect("no death");
    assert_eq!(output.text, "", "the output is empty");
    check_done_row(&root, before);
}

/// Checks the finished done record of the reaped lock reaction.
fn check_done_row(root: &Path, before: std::collections::BTreeMap<String, Vec<u8>>) {
    let after = files(root);
    let event_key = format!(".run/events/{TASK}.jsonl");
    let events = after.get(&event_key).expect("the task event file exists");
    let lines: Vec<&str> = std::str::from_utf8(events)
        .expect("the event file is UTF-8")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    assert_eq!(lines.len(), 1, "one event line");
    match parse_event_line(lines[0]).expect("the line parses").event {
        Event::Done(data) => assert_eq!(data.task, TASK, "the done event's task"),
        other => panic!("expected a done event, got {other:?}"),
    }
    assert_eq!(
        support::read_text(root, &format!("openspec/changes/{FOLDER}/tasks.md")),
        "# Tasks\n\n## 1. A\n\n- [x] 1. When run, it works\n",
        "the task's checkbox is ticked"
    );
    assert!(
        !support::exists(
            root,
            &format!("openspec/changes/{FOLDER}/.run/dead/{TASK}.md")
        ),
        "no dead marker is written"
    );
    let mut expected = before;
    expected.remove(&format!(".run/running/{TASK}.pid"));
    expected.insert(event_key.clone(), after[&event_key].clone());
    expected.insert("tasks.md".to_owned(), after["tasks.md"].clone());
    assert_eq!(after, expected, "the done record is finished");
}

/// Proves a rerun after a recorded death only removes the lock left behind.
///
/// Covers: rust-run/reaped-lock-reaction
#[test]
fn reaped_lock_after_recorded_death() {
    let root = support::repo("reaped-already-dead");
    let change = support::change(&root);
    write_lock(&root, LOCK);
    support::write(
        &root,
        &format!("openspec/changes/{FOLDER}/.run/dead/{TASK}.md"),
        "---\nreason: crashed\n---\nTask execution terminated by watcher reaper (crashed).\n",
    );
    let before = files(&root);
    let output = react(&root, &change, &reaped(DeadReason::Crashed, 4243)).expect("no new death");
    assert_eq!(output.text, "", "the output is empty");
    assert_eq!(
        dead_events(&root),
        vec![(TASK.to_owned(), DeadReason::Crashed)],
        "the missing dead line is added"
    );
    let after = files(&root);
    let event_key = format!(".run/events/{TASK}.jsonl");
    let mut expected = before;
    expected.remove(&format!(".run/running/{TASK}.pid"));
    expected.insert(event_key.clone(), after[&event_key].clone());
    assert_eq!(after, expected, "the dead record is finished");
}

/// Proves "Reaped lock in a worktree": the death is committed and the patch
/// outside the change folder is discarded.
///
/// Covers: rust-run/reaped-lock-in-a-worktree
#[test]
fn reaped_lock_in_a_worktree() {
    let repo = worktree_support::build("reaped");
    let change = repo.worktree.join(CHANGE);
    support::write(
        &repo.worktree,
        &format!("{CHANGE}/.run/running/{TASK}.pid"),
        LOCK,
    );
    support::write(&repo.worktree, "src/a.txt", "a\n");
    let output = react(&repo.checkout, &change, &reaped(DeadReason::Crashed, 4243))
        .expect("the death is recorded");
    assert_eq!(output.text, "", "the output is empty");
    assert!(
        !repo.worktree.join("src/a.txt").exists(),
        "the patch is discarded"
    );
    assert!(
        !support::exists(&repo.worktree, &format!("{CHANGE}/.run/running/{TASK}.pid")),
        "the lock is gone"
    );
    let tip = worktree_support::tip(&repo.checkout, &format!("osq/{FOLDER}"));
    let message = worktree_support::message(&repo.worktree, &tip);
    assert!(
        message.starts_with("osq: 001 task 1 dead, reason crashed\n\n"),
        "the dead commit's subject: {message}"
    );
}

/// Proves a failed dead commit stays an error and leaves the lock.
///
/// Covers: rust-run/reaped-lock-in-a-worktree
#[test]
fn reaped_lock_commit_failure_keeps_the_lock() {
    let repo = worktree_support::build("reaped-refused");
    worktree_support::refuse_commits(&repo);
    let change = repo.worktree.join(CHANGE);
    support::write(
        &repo.worktree,
        &format!("{CHANGE}/.run/running/{TASK}.pid"),
        LOCK,
    );
    let before = worktree_support::tip(&repo.checkout, &format!("osq/{FOLDER}"));
    let error = react(&repo.checkout, &change, &reaped(DeadReason::Crashed, 4243))
        .expect_err("the commit is refused");
    let text = error.to_string();
    let prefix = "run failed: task 1 of 001-a died: crashed; osq could not commit it: ";
    assert!(
        text.starts_with(prefix),
        "the failure starts with {prefix:?}: {text}"
    );
    assert!(text.contains("refused by hook"), "git's output: {text}");
    assert!(
        support::exists(&repo.worktree, &format!("{CHANGE}/.run/running/{TASK}.pid")),
        "the lock stays"
    );
    assert_eq!(
        worktree_support::tip(&repo.checkout, &format!("osq/{FOLDER}")),
        before,
        "the tip is still the approval commit"
    );
}
