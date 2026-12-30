//! Proves a slow git command after the agent exited keeps the task for the
//! next run, while a refused commit lets go of it.

mod support;
mod worktree_support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use osq_core::event::{Event, parse_event_line};
use support::{FOLDER, TASK};
use worktree_support::Repo;

/// The change folder's path inside a tree.
const CHANGE: &str = "openspec/changes/001-a";

/// One row of "Slow git keeps a finished task".
struct Row {
    /// The change-relative file whose existence makes git slow once.
    slow_once: &'static str,
    /// Whether the first run leaves the done marker.
    done_after_first: bool,
}

/// The rows of "Slow git keeps a finished task", in the table's order.
const ROWS: &[Row] = &[
    Row {
        slow_once: ".run/results/1.md",
        done_after_first: false,
    },
    Row {
        slow_once: ".run/done/1",
        done_after_first: true,
    },
];

/// Builds the worktree repository with a one-time slow `git status`.
fn slow_repo(name: &str, slow_once: &str) -> Repo {
    let repo = worktree_support::build(name);
    worktree_support::mode(&repo, "done");
    let config = support::read_text(&repo.checkout, "osq.toml");
    support::write(
        &repo.checkout,
        "osq.toml",
        format!("{config}\n[timeouts]\ngitSeconds = 3\n"),
    );
    let script = repo.checkout.join(".git").join("slow-fsmonitor.sh");
    let counter = repo.checkout.join(".git").join("slow-fsmonitor.count");
    let marker = repo.worktree.join(CHANGE).join(slow_once);
    let text = format!(
        "#!/bin/sh\nif [ -f '{}' ] && [ ! -s '{}' ]; then\n    printf 'slow\\n' >> '{}'\n    sleep 8\nfi\nexit 1\n",
        marker.display(),
        counter.display(),
        counter.display()
    );
    support::write(&repo.checkout, ".git/slow-fsmonitor.sh", text);
    let mut permissions = fs::metadata(&script)
        .expect("the fsmonitor script is written")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script, permissions).expect("the fsmonitor script is executable");
    worktree_support::git(
        &repo.checkout,
        &["config", "core.fsmonitor", &script.to_string_lossy()],
    );
    repo
}

/// The task's parsed events in `root`.
fn events(root: &Path) -> Vec<Event> {
    support::read_text(root, &format!("{CHANGE}/.run/events/{TASK}.jsonl"))
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| parse_event_line(line).expect("the event parses").event)
        .collect()
}

/// How many task events have `kind`.
fn count(events: &[Event], kind: &str) -> usize {
    events
        .iter()
        .filter(|event| event.kind().name() == kind)
        .count()
}

/// Proves every row of "Slow git keeps a finished task".
///
/// Covers: rust-run/slow-git-keeps-a-finished-task
#[test]
fn slow_git_keeps_a_finished_task() {
    for (index, row) in ROWS.iter().enumerate() {
        let case = format!("slow git row {index}");
        let repo = slow_repo(&format!("slow-git-{index}"), row.slow_once);
        let branch = format!("osq/{FOLDER}");
        let before = worktree_support::tip(&repo.checkout, &branch);
        let lock = format!("{CHANGE}/.run/running/{TASK}.pid");
        let output = format!("{CHANGE}/.run/output/{TASK}.jsonl");
        let done = format!("{CHANGE}/.run/done/{TASK}");

        let error = worktree_support::run(&repo, &[FOLDER, TASK])
            .expect_err("the slow git status fails the first run");
        let message = error.to_string();
        assert!(
            message.contains("status"),
            "{case}: the error names status: {message}"
        );
        assert!(
            support::exists(&repo.worktree, &lock),
            "{case}: the lock stays"
        );
        assert!(
            support::exists(&repo.worktree, &output),
            "{case}: the output stays"
        );
        assert_eq!(
            support::exists(&repo.worktree, &done),
            row.done_after_first,
            "{case}: the done marker after the first run"
        );

        let second = worktree_support::run(&repo, &[FOLDER, TASK])
            .expect("the second run finishes the task");
        assert_eq!(second.text, "Task 1 of 001-a done\n", "{case}: the ending");
        let parsed = events(&repo.worktree);
        for kind in ["started", "exited", "done"] {
            assert_eq!(count(&parsed, kind), 1, "{case}: one {kind} line");
        }
        assert!(
            !support::exists(&repo.worktree, &lock),
            "{case}: the lock is gone"
        );
        assert!(
            !support::exists(&repo.worktree, &output),
            "{case}: the output is gone"
        );
        assert!(
            !repo
                .worktree
                .join(CHANGE)
                .join(".run")
                .join("regressed")
                .exists(),
            "{case}: no regressed marker"
        );
        assert_ne!(
            worktree_support::tip(&repo.checkout, &branch),
            before,
            "{case}: the branch gained a commit"
        );
    }
}

/// Proves "Refused commit lets go".
///
/// Covers: rust-run/refused-commit-lets-go
#[test]
fn refused_commit_lets_go() {
    let repo = worktree_support::build("slow-git-refused");
    worktree_support::mode(&repo, "done");
    worktree_support::refuse_commits(&repo);
    worktree_support::run(&repo, &[FOLDER, TASK]).expect_err("the commit is refused");
    assert!(
        support::exists(
            &repo.worktree,
            &format!("{CHANGE}/.run/regressed/change.md")
        ),
        "the change is halted"
    );
    assert!(
        !support::exists(&repo.worktree, &format!("{CHANGE}/.run/running/{TASK}.pid")),
        "the lock is gone"
    );
    assert!(
        !support::exists(
            &repo.worktree,
            &format!("{CHANGE}/.run/output/{TASK}.jsonl")
        ),
        "the output is gone"
    );
}

/// Proves an error before the harness starts removes the lock and output files.
///
/// Covers: rust-run/lock-removed-after-a-run
#[test]
fn a_harness_that_never_starts_lets_go() {
    let root = support::repo("slow-git-no-start");
    support::write(
        &root,
        "osq.toml",
        "[executor]\nharness = \"pi\"\n\n[pi]\nbin = \"/nonexistent/osq-pi\"\n",
    );
    let error = support::run(&root, &[FOLDER, TASK]).expect_err("the harness cannot start");
    assert_eq!(
        error.to_string(),
        format!("run failed: task {TASK} of {FOLDER} cannot start yet"),
        "the failure"
    );
    assert!(
        !support::exists(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/running/{TASK}.pid")
        ),
        "the lock is gone"
    );
    assert!(
        !support::exists(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/output/{TASK}.jsonl")
        ),
        "the output is gone"
    );
}
