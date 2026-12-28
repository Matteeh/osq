//! Proves taking a change's lock keeps osq's bookkeeping out of git.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_kernel_loop::{
    ChangeLockError, HolderKind, LockHolder, LockOutcome, WhenBusy, take_change_lock,
};

/// A fresh scratch folder under `CARGO_TARGET_TMPDIR`, named after its test and row.
fn scratch(test: &str, row: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("change_lock_ignored")
        .join(test)
        .join(row);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Creates one active change folder `001-a` under the scratch root.
fn change_folder(root: &Path) -> PathBuf {
    let change = root.join("openspec/changes/001-a");
    fs::create_dir_all(&change).expect("the change folder is created");
    change
}

/// Writes one file under `change`, creating its parent folders.
fn write_under(change: &Path, relative: &str, text: &str) {
    let path = change.join(relative);
    fs::create_dir_all(path.parent().expect("a file has a parent"))
        .expect("the parent folder is created");
    fs::write(path, text).expect("the file is written");
}

/// Runs git in `cwd` with the isolated config and gives its stdout.
fn git(cwd: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("git writes text")
}

/// Proves git lists only the change's real files, never its bookkeeping.
///
/// Covers: rust-loop/bookkeeping-files-git-lists
#[test]
fn bookkeeping_files_git_lists() {
    let root = scratch("bookkeeping_files_git_lists", "row");
    git(&root, &["init", "-q", "-b", "main"]);
    let change = change_folder(&root);
    let holder = LockHolder::new(HolderKind::Task, 4242, 1000);
    let lock = match take_change_lock(&change, "001-a", &holder, WhenBusy::Skip)
        .expect("the lock is taken")
    {
        LockOutcome::Held(lock) => lock,
        other @ LockOutcome::Skipped => panic!("expected Held, got {other:?}"),
    };
    drop(lock);

    write_under(&change, ".run/delivered/seen", "seen\n");
    write_under(&change, ".run/delivered/.seen.tmp", "tmp\n");
    write_under(&change, ".run/.approved.tmp", "tmp\n");
    write_under(&change, ".run/done/.1.tmp", "tmp\n");
    write_under(&change, ".run/approved", "seal\n");
    write_under(&change, ".run/done/1", "done\n");
    write_under(&change, ".run/events/change.jsonl", "{}\n");

    let listed = git(
        &change,
        &["ls-files", "--others", "--exclude-standard", "."],
    );
    let listed: Vec<&str> = listed.lines().collect();
    assert_eq!(
        listed,
        vec![".run/approved", ".run/done/1", ".run/events/change.jsonl"]
    );
    assert_eq!(
        fs::read_to_string(change.join(".run/.gitignore")).expect("the ignore file reads"),
        "/.gitignore\n/delivery.lock\n/delivered/\n.*.tmp\n"
    );
}

/// Proves an existing `.run/.gitignore` keeps its bytes.
///
/// Covers: rust-loop/existing-run-gitignore
#[test]
fn existing_run_gitignore() {
    let root = scratch("existing_run_gitignore", "row");
    let change = change_folder(&root);
    write_under(&change, ".run/.gitignore", "mine\n");
    let holder = LockHolder::new(HolderKind::Task, 4242, 1000);

    let lock =
        take_change_lock(&change, "001-a", &holder, WhenBusy::Skip).expect("the lock is held");
    assert!(matches!(lock, LockOutcome::Held(_)));
    drop(lock);
    assert_eq!(
        fs::read_to_string(change.join(".run/.gitignore")).expect("the ignore file reads"),
        "mine\n"
    );
}

/// Proves a `.run/.gitignore` that cannot be written fails before the lock opens.
///
/// Covers: rust-loop/run-gitignore-that-cannot-be-written
#[test]
fn run_gitignore_that_cannot_be_written() {
    let root = scratch("run_gitignore_that_cannot_be_written", "row");
    let change = change_folder(&root);
    let run = change.join(".run");
    fs::create_dir_all(&run).expect("the run folder is created");
    let target = root.join("missing").join(".gitignore");
    symlink(&target, run.join(".gitignore")).expect("the dangling link is created");
    let holder = LockHolder::new(HolderKind::Task, 4242, 1000);

    let error = take_change_lock(&change, "001-a", &holder, WhenBusy::Skip)
        .expect_err("writing the ignore fails");
    match error {
        ChangeLockError::Io {
            change: changed,
            message,
        } => {
            assert_eq!(changed, "001-a");
            assert_ne!(message, "");
        }
        other @ ChangeLockError::Busy { .. } => panic!("expected Io, got {other:?}"),
    }
    assert!(!run.join("delivery.lock").exists());
}
