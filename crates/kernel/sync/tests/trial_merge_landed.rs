//! Proves the trial merge joins a landed base to its landed tip before looking
//! for conflicts.

mod support;

use std::fs;

use osq_kernel_config::Timeouts;
use osq_kernel_sync::TrialMerge;
use support::{ChangeTree, SyncRepo};

/// The commit the bridge identity test's scratch repository starts from.
const BRIDGE_SUBJECT: &str = "osq: 002 bridge main";

/// One snapshot of the repository state a trial merge must leave alone.
#[derive(Debug, PartialEq, Eq)]
struct RepoState {
    /// HEAD's commit in the checkout.
    head: String,
    /// The checkout's index bytes.
    index: Vec<u8>,
    /// `git status --porcelain`'s output.
    status: String,
    /// Every branch's ref name and tip.
    branches: String,
}

/// Snapshots HEAD, index bytes, status and branch tips of the checkout.
fn snapshot(repo: &SyncRepo) -> RepoState {
    let checkout = repo.checkout();
    RepoState {
        head: repo.git(checkout, &["rev-parse", "HEAD"]).trim().to_owned(),
        status: repo.git(checkout, &["status", "--porcelain"]),
        index: fs::read(repo.git_path(checkout, "index")).expect("the index reads"),
        branches: repo.git(
            checkout,
            &[
                "for-each-ref",
                "--format=%(refname) %(objectname)",
                "refs/heads",
            ],
        ),
    }
}

/// Adds a worktree change on branch `osq/<folder>` cut from `start`.
fn add_worktree_from(repo: &SyncRepo, folder: &str, start: &str) -> ChangeTree {
    let path = repo
        .checkout()
        .parent()
        .expect("the checkout sits in the scratch folder")
        .join("worktrees")
        .join(folder);
    fs::create_dir_all(path.parent().expect("the worktree has a parent"))
        .expect("the worktree's folder is created");
    let branch = format!("osq/{folder}");
    let _ = repo.git(
        repo.checkout(),
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &branch,
            path.to_str().expect("the worktree path is text"),
            start,
        ],
    );
    ChangeTree {
        folder: folder.to_owned(),
        path: fs::canonicalize(&path).expect("the worktree resolves"),
    }
}

/// Builds the "Trial merge after a land" repository before the row's addition.
fn land_base(name: &str) -> SyncRepo {
    let repo = SyncRepo::new(name);
    repo.write(repo.checkout(), "src/one.txt", "base\n");
    repo.write(repo.checkout(), "src/two.txt", "base\n");
    repo.commit(
        repo.checkout(),
        "base files",
        &["src/one.txt", "src/two.txt"],
    );
    let one = repo.add_worktree("001-a");
    repo.write(&one.path, "src/one.txt", "a\n");
    repo.commit_all(&one.path, "work on 001-a");
    let one_tip = repo.head(&one.path);
    let two = add_worktree_from(&repo, "002-b", &one_tip);
    repo.write(&two.path, "src/one.txt", "b\n");
    repo.commit_all(&two.path, "work on 002-b");
    let message = format!("osq: 001 squash\n\nOsq-Change: 001-a\nOsq-Head: {one_tip}\n");
    repo.main_file("src/one.txt", "a\n", &message);
    repo
}

/// Runs `conflicts` twice, checking the answer, the repository state and the
/// object count.
fn check_conflicts(repo: &SyncRepo, ours: &str, theirs: &str, expected: &[&str]) {
    let expected: Vec<String> = expected.iter().map(|path| (*path).to_owned()).collect();
    let before = snapshot(repo);
    let first = TrialMerge::new(repo.checkout(), &Timeouts::default());
    let paths = first
        .conflicts(ours, theirs, "002-b")
        .expect("the first trial merge runs");
    assert_eq!(paths, expected);
    assert_eq!(snapshot(repo), before);
    let objects = repo.git(repo.checkout(), &["count-objects"]);
    let second = TrialMerge::new(repo.checkout(), &Timeouts::default());
    let paths = second
        .conflicts(ours, theirs, "002-b")
        .expect("the second trial merge runs");
    assert_eq!(paths, expected);
    assert_eq!(snapshot(repo), before);
    assert_eq!(repo.git(repo.checkout(), &["count-objects"]), objects);
}

/// Every commit object in the repository with its id and subject.
fn all_commits(repo: &SyncRepo) -> Vec<(String, String)> {
    let listing = repo.git(
        repo.checkout(),
        &[
            "cat-file",
            "--batch-all-objects",
            "--batch-check=%(objectname) %(objecttype)",
        ],
    );
    let mut commits = Vec::new();
    for line in listing.lines() {
        let mut parts = line.split_whitespace();
        let Some(id) = parts.next() else {
            continue;
        };
        let Some(kind) = parts.next() else {
            continue;
        };
        if kind != "commit" {
            continue;
        }
        let subject = repo.git(repo.checkout(), &["log", "-1", "--format=%s", id]);
        commits.push((id.to_owned(), subject.trim().to_owned()));
    }
    commits
}

/// Proves the row of "Trial merge after a land" with no addition.
///
/// Covers: rust-sync/trial-merge-after-a-land
#[test]
fn after_a_land_with_no_addition() {
    let repo = land_base("trial-land-none");
    check_conflicts(&repo, "osq/002-b", "main", &[]);
}

/// Proves the row where `main` edits `src/one.txt` after the land.
///
/// Covers: rust-sync/trial-merge-after-a-land
#[test]
fn after_a_land_with_main_edit() {
    let repo = land_base("trial-land-main-edit");
    repo.main_file("src/one.txt", "main\n", "main edits one");
    check_conflicts(&repo, "osq/002-b", "main", &["src/one.txt"]);
}

/// Proves the rows where another change adds a file.
///
/// Covers: rust-sync/trial-merge-after-a-land
#[test]
fn after_a_land_with_another_change() {
    let repo = land_base("trial-land-003-c");
    let three = add_worktree_from(&repo, "003-c", "main");
    repo.write(&three.path, "src/three.txt", "c\n");
    repo.commit_all(&three.path, "work on 003-c");
    check_conflicts(&repo, "osq/003-c", "osq/002-b", &[]);
    check_conflicts(&repo, "osq/002-b", "osq/003-c", &[]);
}

/// Proves the row where another change edits the landed file.
///
/// Covers: rust-sync/trial-merge-after-a-land
#[test]
fn after_a_land_with_conflicting_change() {
    let repo = land_base("trial-land-003-c-conflict");
    let three = add_worktree_from(&repo, "003-c", "main");
    repo.write(&three.path, "src/one.txt", "c\n");
    repo.commit_all(&three.path, "work on 003-c");
    check_conflicts(&repo, "osq/003-c", "osq/002-b", &["src/one.txt"]);
}

/// Proves the scenario with two landed bases under one side.
///
/// Covers: rust-sync/trial-merge-after-two-lands
#[test]
fn after_two_lands() {
    let repo = SyncRepo::new("trial-two-lands");
    repo.write(repo.checkout(), "src/one.txt", "base\n");
    repo.write(repo.checkout(), "src/two.txt", "base\n");
    repo.commit(
        repo.checkout(),
        "base files",
        &["src/one.txt", "src/two.txt"],
    );
    let base = repo.head(repo.checkout());

    let one = repo.add_worktree("001-a");
    repo.write(&one.path, "src/one.txt", "a\n");
    repo.commit_all(&one.path, "work on 001-a");
    let one_tip = repo.head(&one.path);

    let zero = add_worktree_from(&repo, "000-z", &base);
    repo.write(&zero.path, "src/two.txt", "z\n");
    repo.commit_all(&zero.path, "work on 000-z");
    let zero_tip = repo.head(&zero.path);

    let two = add_worktree_from(&repo, "002-b", &one_tip);
    repo.write(&two.path, "src/one.txt", "b\n");
    repo.commit_all(&two.path, "work on 002-b");
    let _ = repo.git(&two.path, &["merge", "--no-ff", "--no-edit", &zero_tip]);
    repo.write(&two.path, "src/two.txt", "b\n");
    repo.commit_all(&two.path, "work on 002-b again");

    repo.main_file(
        "src/one.txt",
        "a\n",
        &format!("osq: 001 squash\n\nOsq-Change: 001-a\nOsq-Head: {one_tip}\n"),
    );
    repo.main_file(
        "src/two.txt",
        "z\n",
        &format!("osq: 000 squash\n\nOsq-Change: 000-z\nOsq-Head: {zero_tip}\n"),
    );

    check_conflicts(&repo, "osq/002-b", "main", &[]);
}

/// Proves a bridge needs no git identity and no signature.
///
/// Covers: rust-sync/trial-bridge-needs-no-identity-and-no-signature
#[test]
fn trial_bridge_needs_no_identity_and_no_signature() {
    let repo = land_base("trial-bridge-identity");
    let checkout = repo.checkout();
    let _ = repo.git(checkout, &["config", "user.name", ""]);
    let _ = repo.git(checkout, &["config", "commit.gpgSign", "true"]);
    let _ = repo.git(checkout, &["config", "gpg.program", "osq-missing-gpg"]);

    let merge = TrialMerge::new(checkout, &Timeouts::default());
    let paths = merge
        .conflicts("osq/002-b", "main", "002-b")
        .expect("the bridge commit needs no identity or signature");
    assert!(
        paths.is_empty(),
        "the trial merge finds no conflict: {paths:?}"
    );

    let commits = all_commits(&repo);
    let bridges: Vec<&str> = commits
        .iter()
        .filter(|(_, subject)| subject == BRIDGE_SUBJECT)
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(bridges.len(), 1, "exactly one bridge commit is written");
    let bridge = bridges[0];
    let header = repo.git(checkout, &["cat-file", "-p", bridge]);
    assert!(
        header.contains("\nauthor osq <osq@noreply.invalid> 946684800 +0000\n"),
        "the bridge author and date are fixed: {header}"
    );
    assert!(
        header.contains("\ncommitter osq <osq@noreply.invalid> 946684800 +0000\n"),
        "the bridge committer and date are fixed: {header}"
    );
    assert!(
        !header.lines().any(|line| line.starts_with("gpgsig")),
        "the bridge is not signed: {header}"
    );
}
