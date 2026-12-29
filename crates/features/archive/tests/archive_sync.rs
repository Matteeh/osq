//! Proves a worktree archive syncs the default branch in, or records a stop.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use support::{copy_tree, fixture, run, scratch, tree};

/// The fixture change every scratch repository holds.
const FOLDER: &str = "007-sample";

/// The fixture change folder relative to an `openspec` root.
const CHANGE: &str = "openspec/changes/007-sample";

/// The `osq.toml` every scratch repository holds.
const VCS_TABLE: &str = "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n";

/// The verifier every done task runs.
const VERIFY: &str = "process.exit(0);\n";

/// The archived folder's output line.
const ARCHIVED: &str = "openspec/changes/archive/007-sample on osq/007-sample";

/// One scratch repository and the tree the change sits in.
struct Repo {
    /// The repository root.
    root: PathBuf,
    /// The tree that holds the change.
    tree: PathBuf,
    /// The branch whose tip the archive commits on.
    branch: String,
}

/// Runs git in a folder, ignoring its output.
fn git(repo: &Path, args: &[&str]) {
    let _ = git_output(repo, args);
}

/// Runs git in a folder and gives its standard output.
fn git_output(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {args:?}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("git writes UTF-8")
}

/// Writes one file, creating its parent folders.
fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent")).expect("the parent exists");
    fs::write(path, contents).expect("the file is written");
}

/// Builds a scratch repository with `main` and the change's worktree.
fn repository(root: &Path) -> Repo {
    let repo = root.join("repo");
    fs::create_dir_all(&repo).expect("the repository folder is created");
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.name", "osq"]);
    git(&repo, &["config", "user.email", "osq@example.com"]);
    git(&repo, &["config", "commit.gpgsign", "false"]);
    write(&repo.join("README.md"), "fixture\n");
    write(&repo.join("osq.toml"), VCS_TABLE);
    write(&repo.join("verify.cjs"), VERIFY);
    copy_tree(
        &fixture().join("openspec/specs"),
        &repo.join("openspec/specs"),
    );
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    let base = git_output(&repo, &["rev-parse", "main"]);
    let tree = root.join("trees").join(FOLDER);
    fs::create_dir_all(tree.parent().expect("the tree has a parent"))
        .expect("the trees folder is created");
    let branch = format!("osq/{FOLDER}");
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &branch,
            tree.to_str().expect("the path is UTF-8"),
            "main",
        ],
    );
    copy_tree(&fixture().join(CHANGE), &tree.join(CHANGE));
    write(&tree.join(CHANGE).join(".run/base"), &base);
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "osq: 007 approved"]);
    Repo {
        root: repo,
        tree,
        branch,
    }
}

/// Commits one file on `main`.
fn commit_main(repo: &Repo, path: &str, contents: &str, message: &str) {
    write(&repo.root.join(path), contents);
    git(&repo.root, &["add", "-A"]);
    git(&repo.root, &["commit", "-q", "-m", message]);
}

/// Commits one file on the change's branch.
fn commit_branch(repo: &Repo, path: &str, contents: &str, message: &str) {
    write(&repo.tree.join(path), contents);
    git(&repo.tree, &["add", "-A"]);
    git(&repo.tree, &["commit", "-q", "-m", message]);
}

/// The branch's subject lines, newest first.
fn subjects(repo: &Repo) -> Vec<String> {
    git_output(&repo.tree, &["log", "--format=%s", &repo.branch])
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The branch's tip commit.
fn tip(repo: &Repo) -> String {
    git_output(&repo.tree, &["rev-parse", &repo.branch])
}

/// Asserts the stop record the sync leaves in the change folder.
fn assert_record(repo: &Repo, reason: &str, fragment: &str) {
    let change = repo.tree.join(CHANGE);
    let marker = fs::read_to_string(change.join(".run/regressed/change.md"))
        .expect("the stop record's marker reads");
    assert!(
        marker.starts_with(&format!("---\nreason: {reason}\n---\n")),
        "the marker names {reason}: {marker}"
    );
    assert!(
        marker.contains(fragment),
        "the marker holds {fragment}: {marker}"
    );
    let events = fs::read_to_string(change.join(".run/events/change.jsonl"))
        .expect("the change stream reads");
    let line = events.lines().last().expect("the change stream has a line");
    let value: Value = serde_json::from_str(line).expect("the event line is JSON");
    assert_eq!(value["type"], "regressed", "the last event regressed");
    assert_eq!(
        value["data"]["task"], "change",
        "the event names the change"
    );
    assert_eq!(
        value["data"]["reason"], reason,
        "the event names the reason"
    );
}

/// Asserts the failed archive left the change, specs and branch as they were.
fn assert_untouched(
    repo: &Repo,
    specs: &std::collections::BTreeMap<String, Option<Vec<u8>>>,
    tip: &str,
) {
    assert!(
        !repo
            .tree
            .join("openspec/changes/archive")
            .join(FOLDER)
            .exists(),
        "the change did not archive"
    );
    assert_eq!(
        tree(&repo.tree.join("openspec/specs")),
        *specs,
        "the living specs are the branch's"
    );
    assert_eq!(self::tip(repo), tip, "the branch tip did not move");
}

/// Proves a moved default branch merges in before the archive.
///
/// Covers: rust-archive/archive-after-the-default-branch-moved
#[test]
fn archive_after_the_default_branch_moved() {
    let root = scratch("archive-sync-moved");
    let repo = repository(&root);
    commit_main(&repo, "other.txt", "other\n", "other on main");
    let output = run(&repo.root, &["007"]).expect("the change archives");
    assert_eq!(output.text, ARCHIVED);
    assert_eq!(
        &subjects(&repo)[..2],
        ["osq: 007 archived", "osq: 007 sync main"],
        "the branch gained the sync then the archive"
    );
    assert_eq!(
        fs::read_to_string(repo.tree.join("other.txt")).expect("the file merged in"),
        "other\n"
    );
}

/// Proves a conflicting default branch stops the archive and records it.
///
/// Covers: rust-archive/archive-after-the-default-branch-moved
#[test]
fn archive_after_the_default_branch_conflicts() {
    let root = scratch("archive-sync-conflict");
    let repo = repository(&root);
    commit_branch(&repo, "notes.txt", "branch\n", "branch notes");
    commit_main(&repo, "notes.txt", "main\n", "main notes");
    let specs = tree(&repo.tree.join("openspec/specs"));
    let before = tip(&repo);
    let error = run(&repo.root, &["007"]).expect_err("the sync conflicts");
    assert!(
        error
            .to_string()
            .starts_with("archive failed: 007-sample: notes.txt conflict with main"),
        "the failure carries the stop: {error}"
    );
    assert_record(&repo, "sync_conflict", "notes.txt");
    assert_untouched(&repo, &specs, &before);
}

/// Proves a rewritten requirement stops the archive and records it.
///
/// Covers: rust-archive/archive-after-the-default-branch-moved
#[test]
fn archive_after_the_default_branch_changed_a_requirement() {
    let root = scratch("archive-sync-requirement");
    let repo = repository(&root);
    let path = repo.root.join("openspec/specs/alpha/spec.md");
    let text = fs::read_to_string(&path).expect("the living spec reads");
    write(&path, &text.replace("do alpha one.", "do alpha one, now."));
    git(&repo.root, &["add", "-A"]);
    git(&repo.root, &["commit", "-q", "-m", "main alpha"]);
    let specs = tree(&repo.tree.join("openspec/specs"));
    let before = tip(&repo);
    let error = run(&repo.root, &["007"]).expect_err("the requirement changed");
    assert!(
        error.to_string().starts_with(
            "archive failed: 007-sample: main changed requirements this change rewrites"
        ),
        "the failure carries the stop: {error}"
    );
    assert_record(&repo, "requirement_changed", "Alpha one");
    assert_untouched(&repo, &specs, &before);
}

/// Proves a stopped archive puts the living spec back before the worktree sync.
///
/// Covers: rust-archive/stopped-archive-in-a-worktree
#[test]
fn stopped_archive_in_a_worktree() {
    let root = scratch("archive-sync-stopped");
    let repo = repository(&root);
    let epsilon = repo.tree.join("openspec/specs/epsilon/spec.md");
    let original = fs::read_to_string(&epsilon).expect("the worktree's epsilon spec reads");
    let main_text = format!("{original}A new line on main.\n");
    commit_main(
        &repo,
        "openspec/specs/epsilon/spec.md",
        &main_text,
        "main epsilon",
    );
    write(&epsilon, "half written");
    let record = serde_json::json!({
        "openspec/specs/epsilon/spec.md": original,
    });
    write(
        &repo.tree.join(CHANGE).join(".run/archive-specs.json"),
        &record.to_string(),
    );
    let output = run(&repo.root, &["007"]).expect("the stopped archive runs again");
    assert_eq!(output.text, ARCHIVED);
    assert_eq!(
        fs::read_to_string(&epsilon).expect("the worktree's epsilon spec reads"),
        main_text,
        "the worktree's epsilon spec is main's"
    );
    assert_eq!(
        git_output(
            &repo.tree,
            &["status", "--porcelain", "--untracked-files=all"]
        ),
        "",
        "the worktree is clean"
    );
}

/// Proves a stacked change the default branch does not hold archives without a sync.
///
/// Covers: rust-archive/stacked-change-archives-without-a-sync
#[test]
fn stacked_change_archives_without_a_sync() {
    let root = scratch("archive-sync-stacked");
    let repo = repository(&root);
    let stacked = repo.tree.join(CHANGE).join(".run/stacked-on");
    write(&stacked, "000-base sha256:0\n");
    git(&repo.tree, &["add", "-A"]);
    git(&repo.tree, &["commit", "-q", "-m", "stacked on 000-base"]);
    commit_main(&repo, "other.txt", "other\n", "other on main");
    let output = run(&repo.root, &["007"]).expect("the change archives");
    assert_eq!(output.text, ARCHIVED);
    assert!(
        !subjects(&repo)
            .iter()
            .any(|line| line == "osq: 007 sync main"),
        "the branch has no sync commit"
    );
    assert!(
        !repo.tree.join("other.txt").exists(),
        "the worktree holds no other.txt"
    );
}
