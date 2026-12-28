//! Proves an ended task's record is finished by the next run or reaction.

mod support;
mod worktree_support;

use std::fs;
use std::path::Path;
use std::process::Command;

use osq_core::event::{DeadReason, Envelope, Event, LockReapedData, parse_event_line};
use osq_core::{Feature, Reaction};
use osq_feature_run::RunFeature;
use support::{FOLDER, TASK};
use worktree_support::Repo;

/// The change folder's path inside a tree.
const CHANGE: &str = "openspec/changes/001-a";

/// The start time every crash lock records.
const STARTED_AT: i64 = 1_793_872_800_000;

/// The timestamp every reaction event carries.
const TIMESTAMP: &str = "2026-11-05T10:05:00.000Z";

/// The ticked `tasks.md` of the run fixture.
const TICKED: &str = "# Tasks\n\n## 1. A\n\n- [x] 1. When run, it works\n";

/// Which marker a crash leaves for task 1.
#[derive(Clone, Copy)]
enum Marker {
    /// `.run/done/1` exists.
    Done,
    /// `.run/dead/1.md` names `verify_red`.
    Dead,
}

/// How far the run of task 1 got before it stopped.
#[derive(Clone, Copy)]
enum Step {
    /// Only the marker is written.
    Marker,
    /// The ending event is written too.
    Event,
    /// The checkbox and the task commit are done too.
    Commit,
}

/// A crashed worktree task and the pid its lock names.
struct Crash {
    /// The scratch repository.
    repo: Repo,
    /// The exited pid the lock holds.
    pid: u32,
}

/// The pid of a short program that has already exited.
fn exited_pid() -> u32 {
    let mut child = Command::new("/bin/sh")
        .args(["-c", "exit 0"])
        .spawn()
        .expect("the short program starts");
    let pid = child.id();
    let status = child.wait().expect("the short program is reaped");
    assert!(status.success(), "the short program exits successfully");
    pid
}

/// Builds a crash after `step` for `marker` in a fresh repository.
fn crash(name: &str, marker: Marker, step: Step) -> Crash {
    let repo = worktree_support::build(name);
    let pid = exited_pid();
    let events = format!("{CHANGE}/.run/events/{TASK}.jsonl");
    support::write(&repo.worktree, "src/a.txt", "a\n");
    support::write(
        &repo.worktree,
        &events,
        "{\"type\":\"started\",\"timestamp\":\"2026-01-01T00:00:00.000Z\",\"data\":{\"harness\":\"pi\"}}\n{\"type\":\"exited\",\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"data\":{\"exitCode\":0}}\n",
    );
    support::write(
        &repo.worktree,
        &format!("{CHANGE}/.run/output/{TASK}.jsonl"),
        "",
    );
    support::write(
        &repo.worktree,
        &format!("{CHANGE}/.run/output/.gitignore"),
        "*\n",
    );
    support::write(
        &repo.worktree,
        &format!("{CHANGE}/.run/running/{TASK}.pid"),
        format!("{{\"pid\":{pid},\"startedAt\":{STARTED_AT}}}"),
    );
    match marker {
        Marker::Done => support::write(
            &repo.worktree,
            &format!("{CHANGE}/.run/done/{TASK}"),
            "---\nscope_hash: sha256:00\n---\n",
        ),
        Marker::Dead => support::write(
            &repo.worktree,
            &format!("{CHANGE}/.run/dead/{TASK}.md"),
            "---\nreason: verify_red\n---\nWatcher independent verify failed.\n",
        ),
    }
    if !matches!(step, Step::Marker) {
        let ending = match marker {
            Marker::Done => format!(
                "{{\"type\":\"done\",\"timestamp\":\"2026-01-01T00:00:02.000Z\",\"data\":{{\"task\":\"{TASK}\"}}}}\n"
            ),
            Marker::Dead => format!(
                "{{\"type\":\"dead\",\"timestamp\":\"2026-01-01T00:00:02.000Z\",\"data\":{{\"task\":\"{TASK}\",\"reason\":\"verify_red\"}}}}\n"
            ),
        };
        let previous = support::read_text(&repo.worktree, &events);
        support::write(&repo.worktree, &events, format!("{previous}{ending}"));
    }
    if matches!(step, Step::Commit) {
        commit_step(&repo, marker);
    }
    Crash { repo, pid }
}

/// Makes the task commit a crash after `commit` would have made.
fn commit_step(repo: &Repo, marker: Marker) {
    let events = format!("{CHANGE}/.run/events/{TASK}.jsonl");
    match marker {
        Marker::Done => {
            let tasks = format!("{CHANGE}/tasks.md");
            let text = support::read_text(&repo.worktree, &tasks);
            support::write(&repo.worktree, &tasks, text.replace("- [ ] 1.", "- [x] 1."));
            commit_paths(
                &repo.worktree,
                &[
                    "src/a.txt".to_owned(),
                    format!("{CHANGE}/.run/done/{TASK}"),
                    events,
                    tasks,
                ],
            );
        }
        Marker::Dead => {
            let patch = format!("{CHANGE}/.run/dead/{TASK}.patch");
            support::write(
                &repo.worktree,
                &patch,
                "diff --git a/src/a.txt b/src/a.txt\nnew file mode 100644\n--- /dev/null\n+++ b/src/a.txt\n@@ -0,0 +1 @@\n+a\n",
            );
            fs::remove_file(repo.worktree.join("src/a.txt")).expect("src/a.txt is discarded");
            commit_paths(
                &repo.worktree,
                &[format!("{CHANGE}/.run/dead/{TASK}.md"), patch, events],
            );
        }
    }
}

/// Commits exactly `paths` in the worktree.
fn commit_paths(root: &Path, paths: &[String]) {
    let mut add = vec!["add", "-A", "--"];
    add.extend(paths.iter().map(String::as_str));
    support::git(root, &add);
    support::git(root, &["commit", "-q", "-m", "crash commit"]);
}

/// The events of task 1 in the worktree, parsed.
fn events(repo: &Repo) -> Vec<Event> {
    support::read_text(
        &repo.worktree,
        &format!("{CHANGE}/.run/events/{TASK}.jsonl"),
    )
    .lines()
    .filter(|line| !line.trim().is_empty())
    .map(|line| parse_event_line(line).expect("the event parses").event)
    .collect()
}

/// The commits the branch `osq/001-a` gained since `before`.
fn gained_commits(repo: &Repo, before: &str) -> u64 {
    let after = worktree_support::tip(&repo.checkout, &format!("osq/{FOLDER}"));
    worktree_support::git(
        &repo.checkout,
        &["rev-list", "--count", &format!("{before}..{after}")],
    )
    .trim()
    .parse()
    .expect("a commit count")
}

/// Asserts everything an ended task's recovery leaves behind.
fn check_outcome(repo: &Repo, before: &str, marker: Marker, new_commits: u64, case: &str) {
    let events = events(repo);
    let started = events
        .iter()
        .filter(|event| matches!(event, Event::Started(_)))
        .count();
    assert_eq!(started, 1, "{case}: one started line");
    match marker {
        Marker::Done => check_done(repo, &events, case),
        Marker::Dead => check_dead(repo, &events, case),
    }
    assert_eq!(
        gained_commits(repo, before),
        new_commits,
        "{case}: the number of new commits"
    );
    assert_eq!(
        worktree_support::git(
            &repo.worktree,
            &["status", "--porcelain=v1", "--untracked-files=all"]
        ),
        "",
        "{case}: the worktree's git status is empty"
    );
    assert!(
        !support::exists(&repo.worktree, &format!("{CHANGE}/.run/running/{TASK}.pid")),
        "{case}: the lock is gone"
    );
    assert!(
        !support::exists(
            &repo.worktree,
            &format!("{CHANGE}/.run/output/{TASK}.jsonl")
        ),
        "{case}: the output stream is gone"
    );
    assert!(
        !repo.worktree.join(CHANGE).join(".run/regressed").exists(),
        "{case}: no regressed marker"
    );
}

/// Checks a recovered done task's events, checkbox and file.
fn check_done(repo: &Repo, events: &[Event], case: &str) {
    let done: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            Event::Done(data) => Some(data),
            _ => None,
        })
        .collect();
    assert_eq!(done.len(), 1, "{case}: one done line");
    assert_eq!(done[0].task, TASK, "{case}: the done event");
    assert_eq!(
        support::read_text(&repo.worktree, &format!("{CHANGE}/tasks.md")),
        TICKED,
        "{case}: the checkbox is ticked"
    );
    assert!(
        repo.worktree.join("src/a.txt").is_file(),
        "{case}: src/a.txt exists"
    );
}

/// Checks a recovered dead task's event, patch and discarded file.
fn check_dead(repo: &Repo, events: &[Event], case: &str) {
    let dead: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            Event::Dead(data) => Some(data),
            _ => None,
        })
        .collect();
    assert_eq!(dead.len(), 1, "{case}: one dead line");
    assert_eq!(
        (dead[0].task.as_str(), dead[0].reason),
        (TASK, DeadReason::VerifyRed),
        "{case}: the dead event"
    );
    assert!(
        !repo.worktree.join("src/a.txt").exists(),
        "{case}: src/a.txt is discarded"
    );
    let patch = support::read_text(&repo.worktree, &format!("{CHANGE}/.run/dead/{TASK}.patch"));
    assert!(patch.contains("+a"), "{case}: the patch holds +a: {patch}");
}

/// One `lock_reaped` event matching the crash's lock.
fn reaped_event(crash: &Crash) -> Envelope {
    Envelope {
        timestamp: TIMESTAMP.to_owned(),
        event: Event::LockReaped(LockReapedData {
            task: TASK.to_owned(),
            reason: DeadReason::Timeout,
            pid: crash.pid,
            started_at: STARTED_AT,
        }),
    }
}

/// Proves every row of "Run finishes an ended task".
///
/// Covers: rust-run/run-finishes-an-ended-task
#[test]
fn run_finishes_an_ended_task() {
    let rows = [
        (Marker::Done, Step::Marker, 1u64),
        (Marker::Done, Step::Event, 1),
        (Marker::Done, Step::Commit, 0),
        (Marker::Dead, Step::Marker, 1),
        (Marker::Dead, Step::Event, 1),
        (Marker::Dead, Step::Commit, 0),
    ];
    for (index, (marker, step, new_commits)) in rows.into_iter().enumerate() {
        let case = format!("run row {index}");
        let crash = crash(&format!("ended-run-{index}"), marker, step);
        let before = worktree_support::tip(&crash.repo.checkout, &format!("osq/{FOLDER}"));
        let result = worktree_support::run(&crash.repo, &[FOLDER, TASK]);
        match marker {
            Marker::Done => {
                let output = result.expect("the done task finishes");
                assert_eq!(output.text, "Task 1 of 001-a done\n", "{case}: the output");
            }
            Marker::Dead => {
                let error = result.expect_err("the dead task stays dead");
                assert_eq!(
                    error.to_string(),
                    "run failed: task 1 of 001-a died: verify_red",
                    "{case}: the ending"
                );
            }
        }
        check_outcome(&crash.repo, &before, marker, new_commits, &case);
    }
}

/// Proves every row of "Reaction finishes an ended task".
///
/// Covers: rust-run/reaction-finishes-an-ended-task
#[test]
fn reaction_finishes_an_ended_task() {
    let rows = [
        (Marker::Done, Step::Marker, 1u64),
        (Marker::Done, Step::Event, 1),
        (Marker::Done, Step::Commit, 0),
        (Marker::Dead, Step::Marker, 1),
        (Marker::Dead, Step::Event, 1),
        (Marker::Dead, Step::Commit, 0),
    ];
    for (index, (marker, step, new_commits)) in rows.into_iter().enumerate() {
        let case = format!("reaction row {index}");
        let crash = crash(&format!("ended-react-{index}"), marker, step);
        let before = worktree_support::tip(&crash.repo.checkout, &format!("osq/{FOLDER}"));
        let envelope = reaped_event(&crash);
        let change = crash.repo.worktree.join(CHANGE);
        let output = RunFeature
            .react(&Reaction::new(&crash.repo.checkout, &change, &envelope))
            .expect("the reaction finishes the record");
        assert_eq!(output.text, "", "{case}: the output is empty");
        check_outcome(&crash.repo, &before, marker, new_commits, &case);
    }
}

/// Proves a refused recovery commit halts the change and lets go of the lock.
///
/// Covers: rust-run/refused-recovery-commit-lets-go-of-the-lock
#[test]
fn refused_recovery_commit_lets_go_of_the_lock() {
    let crash = crash("ended-refused", Marker::Done, Step::Marker);
    worktree_support::refuse_commits(&crash.repo);
    let envelope = reaped_event(&crash);
    let change = crash.repo.worktree.join(CHANGE);
    let error = RunFeature
        .react(&Reaction::new(&crash.repo.checkout, &change, &envelope))
        .expect_err("the commit is refused");
    let text = error.to_string();
    let prefix = "run failed: task 1 of 001-a is done, but osq could not commit it: ";
    assert!(
        text.starts_with(prefix),
        "the failure starts with {prefix:?}: {text}"
    );
    assert!(text.contains("refused by hook"), "git's output: {text}");
    let marker = support::read_text(
        &crash.repo.worktree,
        &format!("{CHANGE}/.run/regressed/change.md"),
    );
    assert!(
        marker.starts_with("---\nreason: commit_failed\n---\n"),
        "the halt names commit_failed: {marker}"
    );
    assert!(
        !support::exists(
            &crash.repo.worktree,
            &format!("{CHANGE}/.run/running/{TASK}.pid")
        ),
        "the lock is gone"
    );
    assert!(
        !support::exists(
            &crash.repo.worktree,
            &format!("{CHANGE}/.run/output/{TASK}.jsonl")
        ),
        "the output stream is gone"
    );
}
