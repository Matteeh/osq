//! Proves the patch apply write on scratch repositories.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_vcs::{GitVcs, Vcs, VcsError};

use support::Scratch;

/// The status `git status --porcelain --untracked-files=all` prints for `root`.
fn status(scratch: &Scratch, root: &Path) -> String {
    scratch.git(root, &["status", "--porcelain", "--untracked-files=all"])
}

/// The staged diff `git diff --cached` prints for `root`.
fn staged(scratch: &Scratch, root: &Path) -> String {
    scratch.git(root, &["diff", "--cached"])
}

/// Initializes a repository `repo` whose commit holds `a.txt` (`one\n`).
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

/// Builds the patch of "Patch applied with a path left out", then returns the
/// repository, its `GitVcs` and the patch with the tree clean again.
fn saved_patch(scratch: &Scratch) -> (PathBuf, GitVcs, String) {
    let root = repository(scratch);
    scratch.write("repo/a.txt", "two\n");
    scratch.write("repo/new/b.txt", "b\n");
    scratch.write("repo/skip/deep/c.txt", "c\n");
    let vcs = scratch.vcs(&root);
    let patch = vcs.patch(None).expect("build the patch");
    scratch.write("repo/a.txt", "one\n");
    fs::remove_dir_all(root.join("new")).expect("remove the uncommitted new folder");
    fs::remove_dir_all(root.join("skip")).expect("remove the uncommitted skip folder");
    assert_eq!(status(scratch, &root), "");
    (root, vcs, patch)
}

/// Proves every row of "Patch applied with a path left out".
///
/// Covers: rust-vcs/patch-applied-with-a-path-left-out
#[test]
fn patch_applied_with_a_path_left_out() {
    let rows: [(&str, &[&str], &[&str]); 3] = [
        (
            "none",
            &[],
            &[" M a.txt", "?? new/b.txt", "?? skip/deep/c.txt"],
        ),
        ("skip", &["skip/*"], &[" M a.txt", "?? new/b.txt"]),
        ("skip_and_a", &["skip/*", "a.txt"], &["?? new/b.txt"]),
    ];
    for (row, exclude, expected) in rows {
        let scratch = Scratch::new(&format!("patch_apply_left_out_{row}"));
        let (root, vcs, patch) = saved_patch(&scratch);
        vcs.apply(&patch, exclude).unwrap();
        assert_eq!(staged(&scratch, &root), "", "row {row}");
        let actual = status(&scratch, &root);
        let lines: Vec<&str> = actual.lines().collect();
        assert_eq!(lines, expected, "row {row}");
    }
}

/// Proves "Patch that does not fit".
///
/// Covers: rust-vcs/patch-that-does-not-fit
#[test]
fn patch_that_does_not_fit() {
    let scratch = Scratch::new("patch_apply_does_not_fit");
    let (root, vcs, patch) = saved_patch(&scratch);
    scratch.write("repo/a.txt", "three\n");

    let error = vcs
        .apply(&patch, &[])
        .expect_err("the patch must not fit the tree");

    assert!(matches!(error, VcsError::Failed { .. }), "{error:?}");
    assert_eq!(
        fs::read_to_string(root.join("a.txt")).expect("read the test file"),
        "three\n"
    );
    assert!(!root.join("new/b.txt").exists());
}
