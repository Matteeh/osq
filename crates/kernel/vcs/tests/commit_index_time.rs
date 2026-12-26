//! Proves a refused commit keeps the index file's modification time.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use osq_kernel_vcs::{GitVcs, StatusEntry, Vcs, VcsError};

use support::Scratch;

/// The author the commit index time test uses.
const BOT: &str = "Osq Bot <bot@example.com>";
/// The author date every test write gets.
const AUTHOR_DATE: &str = "2000-01-01T00:00:00+0000";
/// The committer name every test write gets.
const COMMITTER_NAME: &str = "Osq Test";
/// The committer email every test write gets.
const COMMITTER_EMAIL: &str = "osq@example.com";
/// The committer date every test write gets.
const COMMITTER_DATE: &str = "2000-01-01T00:00:00+0000";

/// The time the test writes on the file and the index.
fn kept_time() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::new(1_700_000_000, 250_000_000)
}

/// A `GitVcs` with the isolated settings and the committer and date variables.
fn writes_vcs(scratch: &Scratch, root: &Path) -> GitVcs {
    scratch
        .vcs(root)
        .with_env("GIT_AUTHOR_DATE", AUTHOR_DATE)
        .with_env("GIT_COMMITTER_NAME", COMMITTER_NAME)
        .with_env("GIT_COMMITTER_EMAIL", COMMITTER_EMAIL)
        .with_env("GIT_COMMITTER_DATE", COMMITTER_DATE)
}

/// Sets the modification time of `path` to `modified`.
fn set_modified(path: &Path, modified: SystemTime) {
    let file = fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("open the test file");
    file.set_modified(modified).expect("set the test file time");
}

/// The index file's path, resolved against the repository root.
fn index_file(scratch: &Scratch, root: &Path) -> PathBuf {
    let relative = scratch.git(root, &["rev-parse", "--git-path", "index"]);
    root.join(relative.trim())
}

/// Installs a `pre-commit` hook in `root` that refuses every commit.
fn refused_hook(root: &Path) {
    let hook = root.join(".git/hooks/pre-commit");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("write the test file");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("set the test file mode");
}

/// Builds a repository with commit `base` holding `a.txt` (`one\n`).
fn repository(scratch: &Scratch) -> PathBuf {
    let path = scratch.path().join("repo");
    let _ = scratch.git(
        scratch.path(),
        &[
            "init",
            "-b",
            "main",
            path.to_str().expect("the test path is UTF-8"),
        ],
    );
    let root = fs::canonicalize(path).expect("canonicalize the test path");
    scratch.write("repo/a.txt", "one\n");
    let _ = scratch.git(&root, &["add", "-A"]);
    let _ = scratch.git(&root, &["commit", "-m", "base"]);
    root
}

/// Proves "Refused commit keeps the index's time".
///
/// Covers: rust-vcs/refused-commit-keeps-the-index-s-time
#[test]
fn refused_commit_keeps_the_index_s_time() {
    let scratch = Scratch::new("commit_index_time");
    let root = repository(&scratch);
    let _ = scratch.git(&root, &["config", "core.trustctime", "false"]);
    let kept = kept_time();
    let a = root.join("a.txt");
    set_modified(&a, kept);
    let _ = scratch.git(&root, &["add", "a.txt"]);
    let index = index_file(&scratch, &root);
    set_modified(&index, kept);
    scratch.write("repo/a.txt", "two\n");
    set_modified(&a, kept);
    refused_hook(&root);
    let vcs = writes_vcs(&scratch, &root);

    let error = vcs
        .commit(&["a.txt"], "keep\n", BOT)
        .expect_err("the hook refuses the commit");

    assert!(matches!(error, VcsError::Failed { .. }));
    assert_eq!(
        vcs.status().unwrap(),
        vec![StatusEntry {
            code: " M".to_owned(),
            path: "a.txt".to_owned(),
            from: None,
        }]
    );
    let modified = fs::metadata(&index).unwrap().modified().unwrap();
    assert_eq!(modified, kept);
}
