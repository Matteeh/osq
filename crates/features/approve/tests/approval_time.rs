//! Proves a first approval records when it happened and when the plan was edited.

mod worktree_support;

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use worktree_support::{Repo, SEAL, approve, build, git, scratch_copy};

/// The change every row approves first.
const ALPHA: &str = "001-alpha-twice";
/// The newest edit of the plan's files, in seconds since the Unix epoch.
const EDITED: u64 = 1_790_000_000;
/// The same time as osq writes it.
const EDITED_TEXT: &str = "2026-09-21T14:13:20.000Z";

/// Sets the modification time of one file.
fn edited_at(file: &Path, seconds: u64) {
    fs::File::options()
        .write(true)
        .open(file)
        .and_then(|file| file.set_modified(UNIX_EPOCH + Duration::from_secs(seconds)))
        .expect("the file's time is set");
}

/// Gives a plan its known times: a task edited last, and a prompt written later.
fn age(folder: &Path) {
    age_all(folder);
    edited_at(&folder.join("tasks/1.md"), EDITED);
    fs::write(folder.join("plan-prompt.md"), "# Prompt\n").expect("the prompt is written");
    fs::create_dir_all(folder.join(".run")).expect("the run folder is created");
    fs::write(folder.join(".run/brief-seen"), "x\n").expect("the run file is written");
}

/// Makes every file under `folder` a day older than the newest edit.
fn age_all(folder: &Path) {
    for entry in fs::read_dir(folder).expect("the folder reads").flatten() {
        if entry.path().is_dir() {
            age_all(&entry.path());
        } else {
            edited_at(&entry.path(), EDITED - 86_400);
        }
    }
}

/// The lines of a change folder's own stream, or none without the file.
fn events(folder: &Path) -> Vec<Value> {
    fs::read_to_string(folder.join(".run/events/change.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line is JSON"))
        .collect()
}

/// Whether an event's time lies between `before` and now, as milliseconds.
fn is_recent(event: &Value, before: SystemTime) -> bool {
    let at = event["timestamp"]
        .as_str()
        .and_then(osq_kernel_storage::timestamp_ms)
        .expect("the event has a time");
    let millis = |time: SystemTime| {
        i64::try_from(
            time.duration_since(UNIX_EPOCH)
                .expect("after the epoch")
                .as_millis(),
        )
        .expect("the time fits")
    };
    (millis(before)..=millis(SystemTime::now())).contains(&at)
}

/// Asserts the one line a first approval writes.
fn assert_first(folder: &Path, before: SystemTime, name: &str) {
    let lines = events(folder);
    assert_eq!(lines.len(), 1, "{name}: one line");
    assert_eq!(lines[0]["type"], json!("approved"), "{name}: type");
    assert_eq!(
        lines[0]["data"],
        json!({ "hash": SEAL, "targets": [], "planEditedAt": EDITED_TEXT }),
        "{name}: data"
    );
    assert!(is_recent(&lines[0], before), "{name}: time {lines:?}");
}

/// Copies the alpha change to a second one that then waits for it.
fn second_copy(repo: &Repo) {
    let changes = repo.path.join("openspec/changes");
    let to = changes.join("003-alpha-thrice");
    let status = std::process::Command::new("cp")
        .arg("-r")
        .arg(changes.join(ALPHA))
        .arg(&to)
        .status()
        .expect("cp starts");
    assert!(status.success(), "the change is copied");
}

/// Proves every row of "First approvals".
///
/// Covers: rust-approve/first-approvals
#[test]
fn first_approvals() {
    let root = scratch_copy("first-approval-checkout");
    fs::write(root.join("osq.toml"), "[vcs]\nenabled = false\n").expect("osq.toml is written");
    let folder = root.join("openspec/changes").join(ALPHA);
    age(&folder);
    let before = SystemTime::now();
    approve(&root, &["1"]).expect("git off approves");
    assert_first(&folder, before, "git off");

    let repo = build("first-approval-worktree", &[]);
    age(&repo.path.join("openspec/changes").join(ALPHA));
    second_copy(&repo);
    age(&repo.path.join("openspec/changes/003-alpha-thrice"));
    let before = SystemTime::now();
    approve(&repo.path, &["1"]).expect("the worktree approval passes");
    let copy = repo.worktree_folder(ALPHA);
    assert_first(&copy, before, "worktree");
    let committed = git(
        &repo.path,
        &[
            "show",
            &format!("osq/{ALPHA}:openspec/changes/{ALPHA}/.run/events/change.jsonl"),
        ],
    );
    assert_eq!(committed.lines().count(), 1, "the approval commit holds it");

    let before = SystemTime::now();
    approve(&repo.path, &["3"]).expect("the stacked approval passes");
    let stacked = repo
        .root
        .join("worktrees/repo/.stacked/003-alpha-thrice/openspec/changes/003-alpha-thrice");
    assert_first(&stacked, before, "stacked");
}

/// Proves a second approval of a change adds no line.
///
/// Covers: rust-approve/an-approval-that-is-not-the-first
#[test]
fn an_approval_that_is_not_the_first() {
    let root = scratch_copy("second-approval");
    fs::write(root.join("osq.toml"), "[vcs]\nenabled = false\n").expect("osq.toml is written");
    let folder = root.join("openspec/changes").join(ALPHA);
    approve(&root, &["1"]).expect("the first approval passes");
    let first = events(&folder);
    approve(&root, &["1"]).expect("the second approval passes");
    assert_eq!(events(&folder), first, "no line is added");
}
