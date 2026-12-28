//! Proves the archive appends one `archived` event before any commit.

mod reseal;
mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use support::{copy_tree, fixture, run, scratch};

/// The fixture change every scratch copy holds.
const FOLDER: &str = "007-sample";

/// The fixture change folder relative to a project root.
const CHANGE: &str = "openspec/changes/007-sample";

/// The archived fixture change relative to a project root.
const ARCHIVED: &str = "openspec/changes/archive/007-sample";

/// The archive folder under the project's changes.
const ARCHIVE: &str = "openspec/changes/archive";

/// The `osq.toml` every scratch repository holds.
const VCS_TABLE: &str = "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n";

/// One scratch repository and the tree the change sits in.
struct Repo {
    /// The repository root.
    root: PathBuf,
    /// The worktree that holds the change.
    tree: PathBuf,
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

/// Builds a scratch repository whose change sits in the worktree on its branch.
fn worktree_repository(scratch: &Path) -> Repo {
    let repo = scratch.join("repo");
    fs::create_dir_all(&repo).expect("the repository folder is created");
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.name", "osq"]);
    git(&repo, &["config", "user.email", "osq@example.com"]);
    git(&repo, &["config", "commit.gpgsign", "false"]);
    write(&repo.join("README.md"), "fixture\n");
    write(&repo.join("osq.toml"), VCS_TABLE);
    write(&repo.join("verify.cjs"), "process.exit(0);\n");
    copy_tree(
        &fixture().join("openspec/specs"),
        &repo.join("openspec/specs"),
    );
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    let tree = scratch.join("trees").join(FOLDER);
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
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "osq: 007 approved"]);
    Repo { root: repo, tree }
}

/// Writes an executable `pre-commit` hook that refuses every commit.
fn refusing_hook(repo: &Path) {
    let hook = repo.join(".git").join("hooks").join("pre-commit");
    write(&hook, "#!/bin/sh\necho refused by hook >&2\nexit 1\n");
    set_executable(&hook);
}

/// Makes a hook executable.
#[cfg(unix)]
fn set_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("the hook is executable");
}

/// Makes a hook executable on a platform without Unix modes.
#[cfg(not(unix))]
fn set_executable(path: &Path) {
    let _ = path;
}

/// Parses every event line of one stream.
fn parse_events(text: &str) -> Vec<Value> {
    text.lines()
        .map(|line| serde_json::from_str(line).expect("the event line is JSON"))
        .collect()
}

/// Reads one event stream from disk.
fn read_events(path: &Path) -> Vec<Value> {
    parse_events(&fs::read_to_string(path).expect("the event stream reads"))
}

/// The indices of every `archived` event in `events`.
fn archived_indices(events: &[Value]) -> Vec<usize> {
    events
        .iter()
        .enumerate()
        .filter(|(_, event)| event["type"] == "archived")
        .map(|(index, _)| index)
        .collect()
}

/// Asserts one event is the archive's `archived` event for `archive_path`.
fn assert_archived_event(event: &Value, archive_path: &str) {
    assert_eq!(event["type"], "archived");
    assert_eq!(event["data"], json!({"archivePath": archive_path}));
    let timestamp = event["timestamp"]
        .as_str()
        .expect("the archived event has a timestamp");
    assert!(
        is_iso_utc_ms(timestamp),
        "timestamp {timestamp} is an ISO 8601 UTC time to the millisecond"
    );
}

/// Whether `text` is an ISO 8601 UTC time to the millisecond.
fn is_iso_utc_ms(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 24 {
        return false;
    }
    bytes.iter().enumerate().all(|(index, byte)| match index {
        4 | 7 => *byte == b'-',
        10 => *byte == b'T',
        13 | 16 => *byte == b':',
        19 => *byte == b'.',
        23 => *byte == b'Z',
        _ => byte.is_ascii_digit(),
    })
}

/// Proves a fresh copy's archived event ends its change stream.
///
/// Covers: rust-archive/archived-event
#[test]
fn archived_event_in_a_copy() {
    let root = scratch("archived-event-copy");
    run(&root, &["007"]).expect("the change archives");
    let events = read_events(&root.join(ARCHIVED).join(".run/events/change.jsonl"));
    assert!(!events.is_empty(), "the change stream has lines");
    assert_eq!(
        archived_indices(&events),
        [events.len() - 1],
        "exactly one archived event ends the stream"
    );
    assert_archived_event(&events[events.len() - 1], ARCHIVED);
}

/// Proves a suffixed archive path is the archived event's path.
///
/// Covers: rust-archive/archived-event
#[test]
fn archived_event_in_a_copy_with_the_name_taken() {
    let root = scratch("archived-event-taken");
    fs::create_dir_all(root.join(ARCHIVE).join(FOLDER)).expect("the taken folder is created");
    run(&root, &["007"]).expect("the change archives");
    let archived = format!("{ARCHIVE}/{FOLDER}-1");
    let events = read_events(&root.join(&archived).join(".run/events/change.jsonl"));
    assert!(!events.is_empty(), "the change stream has lines");
    assert_eq!(
        archived_indices(&events),
        [events.len() - 1],
        "exactly one archived event ends the stream"
    );
    assert_archived_event(&events[events.len() - 1], &archived);
}

/// Proves the worktree commit carries the archived event at the tip.
///
/// Covers: rust-archive/archived-event
#[test]
fn archived_event_in_a_worktree_commit() {
    let root = scratch("archived-event-worktree");
    let repo = worktree_repository(&root);
    run(&repo.root, &["007"]).expect("the change archives");
    let branch = format!("osq/{FOLDER}");
    let text = git_output(
        &repo.root,
        &[
            "show",
            &format!("{branch}:{ARCHIVED}/.run/events/change.jsonl"),
        ],
    );
    let events = parse_events(&text);
    assert!(!events.is_empty(), "the change stream has lines");
    assert_eq!(
        archived_indices(&events),
        [events.len() - 1],
        "exactly one archived event ends the stream"
    );
    assert_archived_event(&events[events.len() - 1], ARCHIVED);
}

/// Proves a failed archive commit leaves the archived event before the regressed one.
///
/// Covers: rust-archive/archived-event
#[test]
fn archived_event_before_a_failed_commit() {
    let root = scratch("archived-event-hook-fails");
    let repo = worktree_repository(&root);
    refusing_hook(&repo.root);
    run(&repo.root, &["007"]).expect_err("the commit fails");
    let events = read_events(&repo.tree.join(ARCHIVED).join(".run/events/change.jsonl"));
    assert!(
        events.len() >= 2,
        "the stream holds the archived and regressed events"
    );
    assert_eq!(
        archived_indices(&events),
        [events.len() - 2],
        "exactly one archived event comes before the last line"
    );
    assert_archived_event(&events[events.len() - 2], ARCHIVED);
    assert_eq!(
        events[events.len() - 1]["type"],
        "regressed",
        "the last line is the regressed event"
    );
}

/// Proves the archive creates the events folder and file when missing.
///
/// Covers: rust-archive/archived-event
#[test]
fn archived_event_creates_the_events_folder() {
    let root = scratch("archived-event-missing-folder");
    let change = root.join(CHANGE);
    fs::remove_dir_all(change.join("tasks")).expect("the task files are removed");
    let proposal = change.join("proposal.md");
    let text = fs::read_to_string(&proposal).expect("the proposal reads");
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| !line.starts_with("verify:"))
        .collect();
    fs::write(&proposal, format!("{}\n", kept.join("\n"))).expect("the proposal writes");
    reseal::reseal(&change);
    fs::remove_dir_all(change.join(".run/events")).expect("the events folder is removed");

    run(&root, &["007"]).expect("the change archives");

    let events = read_events(&root.join(ARCHIVED).join(".run/events/change.jsonl"));
    assert_eq!(events.len(), 1, "the created stream holds one line");
    assert_archived_event(&events[0], ARCHIVED);
}
