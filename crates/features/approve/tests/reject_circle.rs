//! Proves rejecting an approved stacked change that waits in a circle, while
//! healthy approvals outside the circle are still refused.

mod support;
mod worktree_support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{FeatureError, Output};
use support::run_args;
use worktree_support::{Repo, approve, build};

/// The fixture change both drafts copy.
const ALPHA: &str = "001-alpha-twice";
/// The change approved into its worktree.
const ORDERS: &str = "001-orders";
/// The change stacked on it.
const TOTALS: &str = "002-totals";
/// The stack whose wait joins the circle.
const MORE: &str = "004-more";
/// The stack outside the circle.
const LATE: &str = "005-late";

/// Proves the way out of a circle.
///
/// Covers: rust-approve/way-out-of-a-circle
#[test]
fn way_out_of_a_circle() {
    let repo = circled("reject_circle_way_out");
    let stacked = stacked_root(&repo);
    let rejected = run_args(
        &repo.path,
        "reject",
        &["004", "--reason", "waits in a circle"],
    )
    .expect("the circle's healthy change is rejected");
    assert_eq!(
        rejected.text,
        format!(
            "Rejected 004 (004-more)\n  Reason: waits in a circle\n  Withdrew stacked approval: {}\n  Restored draft: openspec/changes/004-more\n",
            stacked.join(MORE).display()
        )
    );
    assert!(!stacked.join(MORE).exists(), "the stacked copy is gone");
    assert!(
        repo.path.join("openspec/changes").join(MORE).is_dir(),
        "the draft is back in the checkout"
    );
    let cut = approve(&repo.path, &["2", "--cut"]).expect("the cut succeeds");
    assert!(
        cut.text.starts_with("stacked 002-totals on main: "),
        "cut text: {}",
        cut.text
    );
    let stacked_again = approve(&repo.path, &["4"]).expect("the freed change stacks again");
    assert!(
        stacked_again
            .text
            .contains(&format!("  Stacked: {}\n", stacked.join(MORE).display())),
        "stacked text: {}",
        stacked_again.text
    );
    assert!(stacked.join(MORE).is_dir(), "004-more is stacked again");
    let worktree = repo.worktree_folder(TOTALS);
    assert_eq!(
        fs::read_to_string(worktree.join(".run/stacked-on"))
            .expect("the worktree holds .run/stacked-on"),
        ""
    );
}

/// Proves healthy approvals outside the circle are still refused.
///
/// Covers: rust-approve/healthy-approvals-outside-a-circle-are-still-refused
#[test]
fn healthy_approvals_outside_a_circle_are_still_refused() {
    let repo = circled("reject_circle_healthy");
    add_late(&repo);
    let stacked = stacked_root(&repo);
    let refused = run_args(&repo.path, "reject", &["005", "--reason", "why"]);
    assert_eq!(
        error_message(refused),
        "Change 005-late is approved and healthy; only a failed change may be rejected."
    );
    assert!(stacked.join(MORE).is_dir(), "the circle's stack stays");
    assert!(stacked.join(LATE).is_dir(), "the late stack stays");
    write(&stacked_copy(&repo, MORE).join(".run/running/1.pid"), "1\n");
    let running = run_args(&repo.path, "reject", &["004", "--reason", "why"]);
    assert_eq!(
        error_message(running),
        "Change 004-more has a running task; rejection is refused."
    );
    assert!(stacked.join(MORE).is_dir(), "the circle's stack stays");
    assert!(stacked.join(LATE).is_dir(), "the late stack stays");
}

/// Builds the repository of "Stacked rejections equal TypeScript" with the
/// circle of `002-totals` and `004-more`.
fn circled(name: &str) -> Repo {
    let repo = repository(name);
    approve(&repo.path, &["1"]).expect("the first change is approved");
    approve(&repo.path, &["2"]).expect("the second change is stacked");
    let totals = stacked_copy(&repo, TOTALS);
    let more = stacked_copy(&repo, MORE);
    copy_tree(&totals, &more);
    write(&more.join(".run/stacked-on"), "002-totals x");
    write(&totals.join(".run/stacked-on"), "004-more y overlap alpha");
    repo
}

/// Adds the stacked approval `005-late`, outside the circle.
fn add_late(repo: &Repo) {
    let totals = stacked_copy(repo, TOTALS);
    let late = stacked_copy(repo, LATE);
    copy_tree(&totals, &late);
    write(&late.join(".run/stacked-on"), "002-totals x");
}

/// Builds the scratch repository the scenario rejects in.
fn repository(name: &str) -> Repo {
    let repo = build(name, &[]);
    let changes = repo.path.join("openspec/changes");
    let alpha = changes.join(ALPHA);
    copy_tree(&alpha, &changes.join(ORDERS));
    copy_tree(&alpha, &changes.join(TOTALS));
    fs::remove_dir_all(&alpha).expect("the alpha draft is removed");
    fs::remove_dir_all(changes.join("002-gamma")).expect("the gamma change is removed");
    repo
}

/// The stacked approvals root of `repo`.
fn stacked_root(repo: &Repo) -> PathBuf {
    repo.root.join("worktrees/repo/.stacked")
}

/// The change folder of the stacked approval `folder`.
fn stacked_copy(repo: &Repo, folder: &str) -> PathBuf {
    stacked_root(repo)
        .join(folder)
        .join("openspec/changes")
        .join(folder)
}

/// The failed rejection message, without its `reject failed: ` prefix.
fn error_message(result: Result<Output, FeatureError>) -> String {
    match result {
        Ok(output) => panic!("expected a refusal, got output: {}", output.text),
        Err(error) => {
            let text = error.to_string();
            text.strip_prefix("reject failed: ")
                .unwrap_or(&text)
                .to_owned()
        }
    }
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the parent folder is created");
    }
    fs::write(path, text).expect("the file is written");
}

/// Copies a folder tree, dot folders and files included.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the target folder is created");
    for entry in fs::read_dir(from).expect("the source folder is read") {
        let entry = entry.expect("the folder entry is read");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry type is read").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("the file is copied");
        }
    }
}
