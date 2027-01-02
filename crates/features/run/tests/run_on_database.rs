//! Proves a run commits only code when a database keeps the project's state,
//! and never loses the commit of a task that ended.

mod support;
mod worktree_support;

use std::fs;
use std::path::Path;
use std::process::Command;

use osq_kernel_storage::{ChangeState, StateRecord, StateTask, import_state};

use support::{FOLDER, TASK};
use worktree_support::Repo;

/// The change folder's path in the worktree.
const CHANGE: &str = "openspec/changes/001-a";

/// Runs `body` in a process of its own whose home folder is new and empty,
/// because a project's database lies under the home folder.
fn at_home(test: &str, body: impl FnOnce(&Path)) {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("run_on_database")
        .join(test);
    if std::env::var_os("HOME").as_deref() == Some(home.as_os_str()) {
        return body(&home);
    }
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).expect("create the home folder");
    let run = Command::new(std::env::current_exe().expect("the test binary has a path"))
        .args(["--exact", test, "--nocapture"])
        .env("HOME", &home)
        .output()
        .expect("run the test in its own home");
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

/// A repository whose change has two tasks and its state in a database.
fn build(home: &Path, id: &str) -> (Repo, ChangeState) {
    let repo = worktree_support::build(&format!("database-{id}"));
    let first = support::read_text(&repo.worktree, &format!("{CHANGE}/tasks/1.md"));
    support::write(&repo.worktree, &format!("{CHANGE}/tasks/2.md"), first);
    support::write_seal(&repo.worktree);
    let file = home.join(".osq/projects").join(id).join("osq.db");
    import_state(&repo.worktree, &file).expect("import the state");
    support::remove(&repo.worktree, &format!("{CHANGE}/.run/approved"));
    let config = support::read_text(&repo.checkout, "osq.toml");
    support::write(
        &repo.checkout,
        "osq.toml",
        format!("{config}\n[state]\ndatabase = \"{id}\"\n"),
    );
    worktree_support::git(&repo.checkout, &["commit", "-qam", "name the database"]);
    worktree_support::git(&repo.worktree, &["merge", "-q", "main"]);
    worktree_support::git(&repo.worktree, &["add", "-A", "--", "openspec"]);
    worktree_support::git(&repo.worktree, &["commit", "-q", "-m", "move the state"]);
    let state = ChangeState::at(&repo.worktree.join(CHANGE));
    drop(
        state
            .open_lock()
            .expect("take the lock as every command does"),
    );
    (repo, state)
}

/// The files the last commit of the change's branch changes.
fn last_commit(repo: &Repo) -> (String, String) {
    let tip = worktree_support::tip(&repo.checkout, "osq/001-a");
    let message = worktree_support::message(&repo.worktree, &tip);
    (
        message.lines().next().unwrap_or_default().to_owned(),
        worktree_support::name_status(&repo.worktree, &tip)
            .trim()
            .to_owned(),
    )
}

/// Whether the whole change is halted.
fn is_halted(state: &ChangeState) -> bool {
    state.has(StateRecord::Regressed("change"))
}

/// Proves a done task's commit holds only its code.
///
/// Covers: rust-run/a-done-task-on-a-database
#[test]
fn done_task() {
    at_home("done_task", |home| {
        let (repo, state) = build(home, "done");
        worktree_support::mode(&repo, "done");
        let output = worktree_support::run(&repo, &[FOLDER, TASK]).expect("the run succeeds");
        assert_eq!(output.text, "Task 1 of 001-a done\n");
        assert_eq!(
            last_commit(&repo),
            (
                String::from("osq: 001 task 1 verified"),
                String::from("M\topenspec/changes/001-a/tasks.md\nA\tsrc/a.txt")
            )
        );
        assert_eq!(state.uncommitted_tasks(), []);
        assert_eq!(
            worktree_support::git(&repo.worktree, &["status", "--porcelain"]),
            "",
            "git sees nothing of the state"
        );
    });
}

/// Proves a dead task without a change makes no commit, and none is missing.
///
/// Covers: rust-run/a-dead-task-on-a-database
#[test]
fn dead_task() {
    at_home("dead_task", |home| {
        let (repo, state) = build(home, "dead");
        let before = worktree_support::tip(&repo.checkout, "osq/001-a");
        worktree_support::mode(&repo, "outside");
        worktree_support::run(&repo, &[FOLDER, TASK]).expect_err("the task dies");
        assert!(state.has(StateRecord::Dead(TASK)));
        assert!(!is_halted(&state), "a commit without files is no failure");
        assert_eq!(
            worktree_support::tip(&repo.checkout, "osq/001-a"),
            before,
            "git has nothing to commit"
        );
        assert_eq!(state.uncommitted_tasks(), []);
    });
}

/// Proves the next run makes the commit a crash prevented, and one that failed.
///
/// Covers: rust-run/a-missing-commit-on-a-database
#[test]
fn missing_commit() {
    at_home("missing_commit", |home| {
        let (repo, state) = build(home, "missing");
        support::write(&repo.worktree, "src/a.txt", "a\n");
        state
            .write(StateRecord::Done(TASK), "2026-01-01T00:00:00.000Z\n")
            .expect("end the task as a run that then crashed");
        assert_eq!(
            state.uncommitted_tasks(),
            [StateTask::Done(TASK.to_owned())]
        );
        support::write(&repo.worktree, "other.txt", "other\n");
        let error = worktree_support::run(&repo, &[FOLDER, "2"]).expect_err("the tree is dirty");
        assert_eq!(
            error.to_string(),
            "run failed: spec 001 halted (worktree_dirty)"
        );
        assert_eq!(
            last_commit(&repo),
            (
                String::from("osq: 001 task 1 verified"),
                String::from("A\tsrc/a.txt")
            )
        );
        assert_eq!(state.uncommitted_tasks(), []);

        let (repo, state) = build(home, "refused");
        worktree_support::mode(&repo, "done");
        worktree_support::refuse_commits(&repo);
        worktree_support::run(&repo, &[FOLDER, TASK]).expect_err("the commit fails");
        support::remove(&repo.checkout, ".git/hooks/pre-commit");
        assert!(is_halted(&state));
        let error = worktree_support::run(&repo, &[FOLDER, TASK]).expect_err("it already ended");
        assert_eq!(
            error.to_string(),
            "run failed: Task 1 of 001-a is done; nothing to run"
        );
        assert!(!is_halted(&state));
        assert_eq!(last_commit(&repo).0, "osq: 001 task 1 verified");
    });
}

/// Proves a run that ended early gets its commit from the run that takes over.
///
/// Covers: rust-run/an-ended-run-on-a-database
#[test]
fn ended_run() {
    at_home("ended_run", |home| {
        let (repo, state) = build(home, "ended");
        let mut gone = Command::new("true").spawn().expect("start a process");
        gone.wait().expect("the process ends");
        support::write(&repo.worktree, "src/a.txt", "a\n");
        support::write(
            &repo.worktree,
            &format!("{CHANGE}/.run/output/{TASK}.jsonl"),
            "{}\n",
        );
        let holder = format!("{{\"pid\":{},\"startedAt\":1}}", gone.id());
        state
            .write(StateRecord::Running(TASK), &holder)
            .expect("hold the task as the run that ended");
        state
            .write(StateRecord::Done(TASK), "2026-01-01T00:00:00.000Z\n")
            .expect("end the task");
        let output = worktree_support::run(&repo, &[FOLDER, TASK]).expect("the run takes over");
        assert_eq!(output.text, "Task 1 of 001-a done\n");
        assert_eq!(last_commit(&repo).0, "osq: 001 task 1 verified");
        assert_eq!(state.uncommitted_tasks(), []);
        assert!(!state.has(StateRecord::Running(TASK)));
    });
}
