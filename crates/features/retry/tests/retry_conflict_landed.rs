//! Proves the retry feature's conflict reaction passes over a landed change's lines.

mod conflict_support;
mod support;

use conflict_support::{build, event, git, react, run_tree};
use support::write;

/// The branch every scratch worktree checks out.
const BRANCH: &str = "osq/001-a";

/// Proves a conflict that only holds a landed change's own lines reopens nothing.
///
/// Covers: rust-retry/landed-base-reopens-nothing
#[test]
fn landed_base_reopens_nothing() {
    let project = build(
        "retry_conflict_landed",
        "landed-base",
        &[],
        &[],
        &["1", "2", "3"],
        false,
    );
    git(
        &project.repo,
        &["checkout", "-q", "-b", "osq/000-z", "main"],
    );
    write(&project.repo, "src/beta.txt", "landed\n");
    git(&project.repo, &["add", "-A"]);
    git(&project.repo, &["commit", "-q", "-m", "landed z"]);
    let z_tip = git(&project.repo, &["rev-parse", "osq/000-z"]);
    git(&project.repo, &["checkout", "-q", "main"]);
    git(
        &project.worktree,
        &[
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "merge osq/000-z",
            "osq/000-z",
        ],
    );
    write(&project.worktree, "src/beta.txt", "branch\n");
    git(&project.worktree, &["add", "-A"]);
    git(&project.worktree, &["commit", "-q", "-m", "branch work"]);
    write(&project.repo, "src/beta.txt", "landed\n");
    git(&project.repo, &["add", "-A"]);
    let message = format!("land osq/000-z\n\nOsq-Head: {}", z_tip.trim());
    git(&project.repo, &["commit", "-q", "-m", &message]);
    let tip = git(&project.repo, &["rev-parse", BRANCH]);
    let before = run_tree(&project.change);
    let output = react(&project, &event("main", &["src/beta.txt"]))
        .expect("the landed-base conflict is passed over");
    assert_eq!(output.text, "", "output");
    assert_eq!(
        git(&project.repo, &["rev-parse", BRANCH]),
        tip,
        "branch tip"
    );
    assert_eq!(run_tree(&project.change), before, "every .run file");
}
