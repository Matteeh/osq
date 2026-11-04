//! Helpers shared by the loop's pass tests: scratch folders, change folders,
//! records and git repositories with osq worktrees.
//!
//! Each test binary compiles this module on its own, so some helpers are
//! unused in a given binary even though another test uses them.
#![allow(
    dead_code,
    reason = "several pass test binaries include this module, and each uses only some of its items"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A fresh scratch root under `CARGO_TARGET_TMPDIR`, named after its test and row.
pub fn scratch(test: &str, row: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("pass_tests")
        .join(test)
        .join(row);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Writes one file below a root, creating its folders.
pub fn write_file(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("the file path has a folder"))
        .expect("the file's folder is created");
    fs::write(path, text).expect("the file is written");
}

/// Creates one active change folder and returns its path.
pub fn active_change(root: &Path, folder: &str) -> PathBuf {
    let path = root.join("openspec").join("changes").join(folder);
    fs::create_dir_all(&path).expect("the change folder is created");
    path
}

/// One task file's text.
pub fn task(id: &str) -> String {
    format!("---\ntitle: \"Task {id}\"\nscope: []\n---\n")
}

/// Creates an active change with task files `1` through `tasks`.
pub fn change_with_tasks(root: &Path, folder: &str, tasks: u64) -> PathBuf {
    let change = active_change(root, folder);
    for id in 1..=tasks {
        write_file(&change, &format!("tasks/{id}.md"), &task(&id.to_string()));
    }
    change
}

/// Writes a change's `.run/approved` marker.
pub fn approved(change: &Path) {
    write_file(change, ".run/approved", "");
}

/// Writes a change's `.run/done/<task>` marker.
pub fn done(change: &Path, task: &str) {
    write_file(change, &format!(".run/done/{task}"), "");
}

/// Writes a change's `.run/dead/<task>.md` marker.
pub fn dead(change: &Path, task: &str) {
    write_file(
        change,
        &format!(".run/dead/{task}.md"),
        "---\nreason: no_result\n---\n",
    );
}

/// Writes a change's `.run/regressed/<task>.md` marker.
pub fn regressed(change: &Path, task: &str) {
    write_file(
        change,
        &format!(".run/regressed/{task}.md"),
        "---\nreason: sync_failed\n---\n",
    );
}

/// Writes a change's `.run/regressed/change.md` marker.
pub fn change_regressed(change: &Path) {
    write_file(
        change,
        ".run/regressed/change.md",
        "---\nreason: sync_failed\n---\n",
    );
}

/// Writes a change's running lock for one task.
pub fn running_lock(change: &Path, task: &str) {
    write_file(
        change,
        &format!(".run/running/{task}.pid"),
        "{\"pid\":1,\"startedAt\":0}",
    );
}

/// Writes a change's `.run/paused.md` record.
pub fn pause(change: &Path, task: &str, until: &str) {
    write_file(
        change,
        ".run/paused.md",
        &format!("---\ntask: \"{task}\"\nuntil: \"{until}\"\nsource: harness\n---\n"),
    );
}

/// Writes `openspec/.run/autopilot-stop.md` with the given reason and item.
pub fn autopilot_stop(root: &Path, reason: &str, item: &str) {
    write_file(
        root,
        "openspec/.run/autopilot-stop.md",
        &format!(
            "---\nreason: {reason}\nitem: {item}\ncommand: osq resume\nat: \"2026-11-04T09:00:00.000Z\"\n---\n"
        ),
    );
}

/// An active change with tasks, approved and with task `1` done.
pub fn running_change(root: &Path, folder: &str, tasks: u64) -> PathBuf {
    let change = change_with_tasks(root, folder, tasks);
    approved(&change);
    done(&change, "1");
    change
}

/// The path of one change's `change.jsonl`.
pub fn change_events(change: &Path) -> PathBuf {
    change.join(".run").join("events").join("change.jsonl")
}

/// Reads one change's `change.jsonl`, or nothing when it does not exist.
pub fn read_change_events(change: &Path) -> String {
    fs::read_to_string(change_events(change)).unwrap_or_default()
}

/// Runs git in `root` with a fixed identity, failing when it fails.
pub fn git(root: &Path, args: &[&str]) -> String {
    let output = git_output(root, args);
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Runs git in `root` with a fixed identity and gives its output.
pub fn git_output(root: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .current_dir(root)
        .arg("-c")
        .arg("user.name=Test")
        .arg("-c")
        .arg("user.email=test@example.com")
        .arg("-c")
        .arg("commit.gpgsign=false")
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git runs")
}

/// Builds a repository on `main` with the given files committed.
pub fn repository(root: &Path, files: &[(&str, &str)]) -> String {
    git(root, &["init", "-b", "main", "."]);
    for (relative, text) in files {
        write_file(root, relative, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "--allow-empty", "-m", "initial"])
}

/// Adds a worktree on `osq/<folder>` and moves the checkout's change folder
/// into it, as approval does, then gives the worktree's path.
pub fn osq_worktree(root: &Path, folder: &str) -> PathBuf {
    let name = root
        .file_name()
        .expect("the scratch root has a name")
        .to_string_lossy();
    let path = root
        .parent()
        .expect("the scratch root has a parent")
        .join(format!("{name}-{folder}-worktree"));
    let _ = fs::remove_dir_all(&path);
    let path_text = path.to_str().expect("the worktree path is UTF-8");
    let branch = format!("osq/{folder}");
    git(root, &["worktree", "add", path_text, "-b", &branch]);
    let source = root.join("openspec").join("changes").join(folder);
    let target = path.join("openspec").join("changes").join(folder);
    if source.is_dir() {
        fs::create_dir_all(
            target
                .parent()
                .expect("the worktree change folder has a parent"),
        )
        .expect("the worktree change folder is created");
        fs::rename(source, target).expect("the change folder moves into its worktree");
    }
    path
}

/// Copies a folder's tree into `to`.
pub fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the copied folder is created");
    for entry in fs::read_dir(from).expect("the source folder is read") {
        let entry = entry.expect("a source entry is read");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry type is read").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("the source file is copied");
        }
    }
}
