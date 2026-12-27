//! Proves commits and merges on a git with no identity of its own.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_vcs::{MergeOutcome, StatusEntry, Vcs};

use support::Scratch;

/// The author the identity tests commit as.
const BOT: &str = "Osq Bot <bot@example.com>";
/// The author name the identity tests expect.
const BOT_NAME: &str = "Osq Bot";
/// The author email the identity tests expect.
const BOT_EMAIL: &str = "bot@example.com";

/// The commit `rev` names in the repository.
fn rev(scratch: &Scratch, root: &Path, rev: &str) -> String {
    scratch.git(root, &["rev-parse", rev]).trim().to_owned()
}

/// One `git log -1` format value for `commit`, trimmed.
fn log_format(scratch: &Scratch, root: &Path, commit: &str, format: &str) -> String {
    scratch
        .git(root, &["log", "-1", &format!("--format={format}"), commit])
        .trim()
        .to_owned()
}

/// The name and email `format` prints for `commit`, as a pair.
fn ident(scratch: &Scratch, root: &Path, commit: &str, format: &str) -> (String, String) {
    let text = log_format(scratch, root, commit, format);
    let mut lines = text.lines().map(str::to_owned);
    (
        lines.next().unwrap_or_default(),
        lines.next().unwrap_or_default(),
    )
}

/// The commits `git rev-list --parents` names after `commit`, in order.
fn parents(scratch: &Scratch, root: &Path, commit: &str) -> Vec<String> {
    scratch
        .git(root, &["rev-list", "--parents", "-n", "1", commit])
        .split_whitespace()
        .skip(1)
        .map(str::to_owned)
        .collect()
}

/// Sets one repository config key with the scratch git.
fn configure(scratch: &Scratch, root: &Path, key: &str, value: &str) {
    let _ = scratch.git(root, &["config", key, value]);
}

/// Builds a repository with `base`, `feature` and an unstaged `two` in `a.txt`.
fn identity_repo(scratch: &Scratch, dir: &str) -> PathBuf {
    let path = scratch.path().join(dir);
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
    scratch.write(&format!("{dir}/a.txt"), "one\n");
    let _ = scratch.git(&root, &["add", "-A"]);
    let _ = scratch.git(&root, &["commit", "-m", "base"]);
    let base = rev(scratch, &root, "HEAD");
    let _ = scratch.git(&root, &["branch", "feature", &base]);
    let _ = scratch.git(&root, &["checkout", "feature"]);
    scratch.write(&format!("{dir}/f.txt"), "f\n");
    let _ = scratch.git(&root, &["add", "-A"]);
    let _ = scratch.git(&root, &["commit", "-m", "feature"]);
    let _ = scratch.git(&root, &["checkout", "main"]);
    scratch.write(&format!("{dir}/a.txt"), "one\ntwo\n");
    configure(scratch, &root, "user.useConfigOnly", "true");
    root
}

/// Asserts `commit`'s author is the bot and its committer is `expected`.
fn check_commit(scratch: &Scratch, root: &Path, commit: &str, expected: (&str, &str)) {
    assert_eq!(
        ident(scratch, root, commit, "%an%n%ae"),
        (BOT_NAME.to_owned(), BOT_EMAIL.to_owned())
    );
    assert_eq!(
        ident(scratch, root, commit, "%cn%n%ce"),
        (expected.0.to_owned(), expected.1.to_owned())
    );
}

/// Builds a fresh repository with `config` and commits one path.
fn assert_path_commit(
    scratch: &Scratch,
    dir: &str,
    config: &[(&str, &str)],
    expected: (&str, &str),
) {
    let root = identity_repo(scratch, dir);
    for &(key, value) in config {
        configure(scratch, &root, key, value);
    }
    let vcs = scratch.vcs(&root);
    let commit = vcs
        .commit(&["a.txt"], "m\n", BOT)
        .expect("commit the staged path");
    assert_eq!(commit, rev(scratch, &root, "HEAD"));
    check_commit(scratch, &root, &commit, expected);
}

/// Builds a fresh repository and commits the staged index with no paths.
fn assert_empty_commit(scratch: &Scratch, dir: &str, expected: (&str, &str)) {
    let root = identity_repo(scratch, dir);
    let vcs = scratch.vcs(&root);
    vcs.stage(&["a.txt"]).expect("stage the path");
    let commit = vcs
        .commit(&[], "m\n", BOT)
        .expect("commit the staged index");
    assert_eq!(commit, rev(scratch, &root, "HEAD"));
    check_commit(scratch, &root, &commit, expected);
}

/// Builds a fresh repository with `config` and commits a tree.
fn assert_tree_commit(
    scratch: &Scratch,
    dir: &str,
    config: &[(&str, &str)],
    expected: (&str, &str),
) {
    let root = identity_repo(scratch, dir);
    for &(key, value) in config {
        configure(scratch, &root, key, value);
    }
    let vcs = scratch.vcs(&root);
    let commit = vcs
        .commit_tree("feature", "main", "m\n", BOT, &[])
        .expect("commit the tree");
    check_commit(scratch, &root, &commit, expected);
}

/// Proves every row of "Committer of a commit".
///
/// Covers: rust-vcs/committer-of-a-commit
#[test]
fn committer_of_a_commit() {
    let scratch = Scratch::new("git_no_identity_committer");
    let bot = (BOT_NAME, BOT_EMAIL);
    let ada = ("Ada", "ada@example.com");
    let both = [("user.name", "Ada"), ("user.email", "ada@example.com")];
    assert_path_commit(&scratch, "row0", &[], bot);
    assert_empty_commit(&scratch, "row1", bot);
    assert_tree_commit(&scratch, "row2", &[], bot);
    assert_path_commit(&scratch, "row3", &[("user.name", "Ada")], bot);
    assert_path_commit(&scratch, "row4", &both, ada);
    assert_tree_commit(&scratch, "row5", &both, ada);
}

/// Builds the repository of "Merges on a repository" with git identity off,
/// giving its root, `mainside` and `clean`'s commit.
fn merge_repo(scratch: &Scratch) -> (PathBuf, String, String) {
    let dir = "repo";
    let path = scratch.path().join(dir);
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
    scratch.write(&format!("{dir}/a.txt"), "one\n");
    scratch.write(&format!("{dir}/b.txt"), "b\n");
    let _ = scratch.git(&root, &["add", "-A"]);
    let _ = scratch.git(&root, &["commit", "-m", "base"]);
    let base = rev(scratch, &root, "HEAD");
    let _ = scratch.git(&root, &["branch", "clean", &base]);
    let _ = scratch.git(&root, &["checkout", "clean"]);
    scratch.write(&format!("{dir}/n.txt"), "n\n");
    let _ = scratch.git(&root, &["add", "-A"]);
    let _ = scratch.git(&root, &["commit", "-m", "clean"]);
    let clean = rev(scratch, &root, "HEAD");
    let _ = scratch.git(&root, &["branch", "clash", &base]);
    let _ = scratch.git(&root, &["checkout", "clash"]);
    for file in ["a.txt", "b.txt"] {
        scratch.write(&format!("{dir}/{file}"), "clash\n");
    }
    let _ = scratch.git(&root, &["add", "-A"]);
    let _ = scratch.git(&root, &["commit", "-m", "clash"]);
    let _ = scratch.git(&root, &["checkout", "main"]);
    for file in ["a.txt", "b.txt"] {
        scratch.write(&format!("{dir}/{file}"), "main\n");
    }
    let _ = scratch.git(&root, &["add", "-A"]);
    let _ = scratch.git(&root, &["commit", "-m", "mainside"]);
    let mainside = rev(scratch, &root, "HEAD");
    configure(scratch, &root, "user.useConfigOnly", "true");
    (root, mainside, clean)
}

/// Proves every step of "Merges without a git identity".
///
/// Covers: rust-vcs/merges-without-a-git-identity
#[test]
fn merges_without_a_git_identity() {
    let scratch = Scratch::new("git_no_identity_merge");
    let (root, mainside, clean) = merge_repo(&scratch);
    let vcs = scratch.vcs(&root);
    let merge_head = root.join(".git").join("MERGE_HEAD");

    assert_eq!(
        vcs.merge("clash", false).expect("merge clash"),
        MergeOutcome::Conflict {
            paths: vec!["a.txt".to_owned(), "b.txt".to_owned()],
        }
    );
    assert!(merge_head.exists());
    vcs.merge_abort().expect("abort the conflict");
    assert_eq!(
        vcs.status().expect("read status"),
        Vec::<StatusEntry>::new()
    );
    assert_eq!(
        vcs.merge("clean", true).expect("squash clean"),
        MergeOutcome::Clean
    );
    assert_eq!(rev(&scratch, &root, "HEAD"), mainside);
    let _ = scratch.git(&root, &["reset", "--hard"]);
    assert_eq!(
        vcs.merge("clean", false).expect("merge clean"),
        MergeOutcome::Clean
    );
    assert!(merge_head.exists());
    let commit = vcs.commit(&[], "merged\n", BOT).expect("commit the merge");
    assert_eq!(commit, rev(&scratch, &root, "HEAD"));
    assert_eq!(parents(&scratch, &root, &commit), vec![mainside, clean]);
    assert_eq!(
        ident(&scratch, &root, &commit, "%cn%n%ce"),
        (BOT_NAME.to_owned(), BOT_EMAIL.to_owned())
    );
}
