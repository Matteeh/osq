//! Proves retrying a waiting change in its stacked copy.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use support::{copy_tree, failed_message, fixture, run, scratch, tree, write};

/// The author every scratch repository's commits carry.
const AUTHOR: &str = "osq <osq@example.com>";

/// Writes one file at an absolute path, creating its parent folders.
fn write_file(path: &Path, contents: impl AsRef<[u8]>) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the file's folders are created");
    }
    fs::write(path, contents).expect("the file is written");
}

/// Runs git in a folder with the fixed author, giving its standard output.
fn git(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=osq",
            "-c",
            "user.email=osq@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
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

/// Builds a scratch repository whose stacked approvals hold `002-change`.
fn repository(root: &Path) -> (PathBuf, PathBuf) {
    let repo = root.join("repo");
    fs::create_dir_all(&repo).expect("the repository folder is created");
    git(&repo, &["init", "-q", "-b", "main"]);
    let worktree_root = root.join("trees");
    write(
        &repo,
        "osq.toml",
        format!(
            "[vcs]\nenabled = true\nauthor = \"{AUTHOR}\"\nworktreeRoot = \"{}\"\n",
            worktree_root.display()
        ),
    );
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    let change = worktree_root
        .join("repo")
        .join(".stacked")
        .join("002-change")
        .join("openspec")
        .join("changes")
        .join("002-change");
    copy_tree(&fixture("active-project").join("002-change"), &change);
    (repo, change)
}

/// The retry text of the `change-002` golden.
fn golden_text() -> String {
    let text = fs::read_to_string(fixture("active-golden").join("change-002.txt"))
        .expect("the golden reads");
    let rest = text
        .strip_prefix("outcome: output\n")
        .expect("the golden is an output");
    let (body, _) = rest.split_once("tree:\n").expect("the golden has a tree");
    body.to_owned()
}

/// Proves a waiting change that halted is retried in its stacked copy.
///
/// Covers: rust-retry/a-waiting-change-that-halted
#[test]
fn waiting_change_that_halted() {
    let root = scratch("retry_stacked", "halted");
    let (repo, change) = repository(&root);
    let before = tree(&change);
    let output = run(&repo, ["2", "change"]).expect("the waiting change retries");
    assert_eq!(output.text, golden_text());
    let after = tree(&change);
    let mut expected = before.clone();
    let marker = expected
        .remove(".run/regressed/change.md")
        .expect("the active marker exists");
    expected.insert(".run/regressed/change.1.md".to_owned(), marker);
    let events = ".run/events/change.jsonl";
    assert_eq!(
        after.len(),
        expected.len() + 1,
        "only the retry event is added"
    );
    for (path, bytes) in &expected {
        assert_eq!(after.get(path), Some(bytes), "{path} keeps its bytes");
    }
    assert!(
        after
            .keys()
            .all(|path| expected.contains_key(path) || path == events),
        "every other file keeps its bytes"
    );
    let text = String::from_utf8(after[events].clone()).expect("the event stream is UTF-8");
    let events: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).expect("the event line is JSON"))
        .collect();
    assert_eq!(events.len(), 1, "the retry's event is written");
    assert_eq!(events[0]["type"], "retry");
    assert_eq!(events[0]["data"]["target"], "change");
    assert_eq!(events[0]["data"]["reason"], "change_verify_red");
    assert_eq!(events[0]["data"]["attempt"], 2);
}

/// Proves a waiting change whose plan was edited is refused untouched.
///
/// Covers: rust-retry/a-waiting-change-whose-plan-was-edited
#[test]
fn waiting_change_whose_plan_was_edited() {
    let root = scratch("retry_stacked", "plan-edited");
    let (repo, change) = repository(&root);
    let proposal = change.join("proposal.md");
    let mut text = fs::read_to_string(&proposal).expect("the proposal reads");
    text.push_str("\nA new line.\n");
    write_file(&proposal, text);
    let before = tree(&change);
    let error = run(&repo, ["2", "change"]).expect_err("the edited plan is refused");
    assert_eq!(
        failed_message(error),
        "Change 002 no longer matches its approved hash. Run `osq approve 002` before retrying."
    );
    assert_eq!(tree(&change), before, "every file keeps its bytes");
}
