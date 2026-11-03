//! Proves a commit keeps a staged rename and that a refused commit puts the
//! index back as it was.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use osq_kernel_vcs::{GitVcs, StatusEntry, Vcs, VcsError};

use support::Scratch;

/// The author the commit gap tests use.
const BOT: &str = "Osq Bot <bot@example.com>";
/// The author date every test write gets.
const AUTHOR_DATE: &str = "2000-01-01T00:00:00+0000";
/// The committer name every test write gets.
const COMMITTER_NAME: &str = "Osq Test";
/// The committer email every test write gets.
const COMMITTER_EMAIL: &str = "osq@example.com";
/// The committer date every test write gets.
const COMMITTER_DATE: &str = "2000-01-01T00:00:00+0000";

/// A `GitVcs` with the isolated settings and the committer and date variables.
fn writes_vcs(scratch: &Scratch, root: &Path) -> GitVcs {
    scratch
        .vcs(root)
        .with_env("GIT_AUTHOR_DATE", AUTHOR_DATE)
        .with_env("GIT_COMMITTER_NAME", COMMITTER_NAME)
        .with_env("GIT_COMMITTER_EMAIL", COMMITTER_EMAIL)
        .with_env("GIT_COMMITTER_DATE", COMMITTER_DATE)
}

/// The commit `rev` names in the repository.
fn rev(scratch: &Scratch, root: &Path, rev: &str) -> String {
    scratch.git(root, &["rev-parse", rev]).trim().to_owned()
}

/// The committed paths of `commit`, in tree order.
fn tree_paths(scratch: &Scratch, root: &Path, commit: &str) -> Vec<String> {
    scratch
        .git(root, &["ls-tree", "--name-only", commit])
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

/// The commit `commit`'s file `path` holds.
fn file_at(scratch: &Scratch, root: &Path, commit: &str, path: &str) -> String {
    scratch.git(root, &["show", &format!("{commit}:{path}")])
}

/// The index file's path, resolved against the repository root.
fn index_file(scratch: &Scratch, root: &Path) -> PathBuf {
    let relative = scratch.git(root, &["rev-parse", "--git-path", "index"]);
    root.join(relative.trim())
}

/// One status entry with its literal code, path and old path.
fn entry(code: &str, path: &str, from: Option<&str>) -> StatusEntry {
    StatusEntry {
        code: code.to_owned(),
        path: path.to_owned(),
        from: from.map(str::to_owned),
    }
}

/// Builds a repository with commit `base` holding `files` and gives its root
/// and `base`.
fn repository(scratch: &Scratch, files: &[(&str, &str)]) -> (PathBuf, String) {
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
    for (name, contents) in files {
        scratch.write(&format!("repo/{name}"), contents);
    }
    let _ = scratch.git(&root, &["add", "-A"]);
    let _ = scratch.git(&root, &["commit", "-m", "base"]);
    let base = rev(scratch, &root, "HEAD");
    (root, base)
}

/// Proves "Commit keeps a staged rename".
///
/// Covers: rust-vcs/commit-keeps-a-staged-rename
#[test]
fn commit_keeps_a_staged_rename() {
    let scratch = Scratch::new("commit_gaps_rename");
    let (root, base) = repository(&scratch, &[("old.txt", "a\n"), ("gone.txt", "g\n")]);
    let _ = scratch.git(&root, &["mv", "old.txt", "new.txt"]);
    fs::remove_file(root.join("gone.txt")).unwrap();
    scratch.write("repo/record.md", "r\n");
    let vcs = writes_vcs(&scratch, &root);

    let commit = vcs
        .commit(
            &["gone.txt", "new.txt", "old.txt", "record.md"],
            "keep\n",
            BOT,
        )
        .unwrap();

    assert_eq!(commit, rev(&scratch, &root, "HEAD"));
    let parents = scratch.git(&root, &["rev-list", "--parents", "-n", "1", &commit]);
    assert_eq!(
        parents.split_whitespace().skip(1).collect::<Vec<_>>(),
        vec![base.as_str()]
    );
    assert_eq!(
        tree_paths(&scratch, &root, &commit),
        vec!["new.txt".to_owned(), "record.md".to_owned()]
    );
    assert_eq!(file_at(&scratch, &root, &commit, "new.txt"), "a\n");
    assert_eq!(file_at(&scratch, &root, &commit, "record.md"), "r\n");
    assert_eq!(vcs.status().unwrap(), Vec::<StatusEntry>::new());
}

/// Installs a `pre-commit` hook in `root` that refuses every commit.
fn refused_hook(root: &Path) {
    let hook = root.join(".git/hooks/pre-commit");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("write the test file");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("set the test file mode");
}

/// Proves "Refused commit restores the index".
///
/// Covers: rust-vcs/refused-commit-restores-the-index
#[test]
fn refused_commit_restores_the_index() {
    let scratch = Scratch::new("commit_gaps_refused");
    let (root, base) = repository(&scratch, &[("a.txt", "one\n"), ("b.txt", "b\n")]);
    scratch.write("repo/a.txt", "one\ntwo\n");
    scratch.write("repo/b.txt", "b2\n");
    let _ = scratch.git(&root, &["add", "b.txt"]);
    scratch.write("repo/c.txt", "c\n");
    refused_hook(&root);
    let index = index_file(&scratch, &root);
    let before = fs::read(&index).unwrap();
    let vcs = writes_vcs(&scratch, &root);

    let error = vcs
        .commit(&["a.txt", "c.txt"], "keep\n", BOT)
        .expect_err("the hook refuses the commit");

    assert!(matches!(error, VcsError::Failed { .. }));
    assert_eq!(rev(&scratch, &root, "HEAD"), base);
    assert_eq!(fs::read(&index).unwrap(), before);
    assert_eq!(
        vcs.status().unwrap(),
        vec![
            entry(" M", "a.txt", None),
            entry("M ", "b.txt", None),
            entry("??", "c.txt", None),
        ]
    );
}

/// Proves a refused commit removes the index when it held none before.
///
/// Covers: rust-vcs/refused-commit-restores-the-index
#[test]
fn refused_commit_removes_a_missing_index() {
    let scratch = Scratch::new("commit_gaps_no_index");
    let (root, base) = repository(&scratch, &[("a.txt", "one\n")]);
    scratch.write("repo/a.txt", "one\ntwo\n");
    refused_hook(&root);
    let index = index_file(&scratch, &root);
    fs::remove_file(&index).unwrap();
    let vcs = writes_vcs(&scratch, &root);

    let error = vcs
        .commit(&["a.txt"], "keep\n", BOT)
        .expect_err("the hook refuses the commit");

    assert!(matches!(error, VcsError::Failed { .. }));
    assert_eq!(rev(&scratch, &root, "HEAD"), base);
    assert!(!index.exists());
}
