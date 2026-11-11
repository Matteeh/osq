//! Proves a pass rebuilds a missing worktree before it reads the changes, and
//! reports it once per loop run.

mod pass_support;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use osq_core::{Command, Feature, FeatureError, Invocation, Output};
use osq_kernel_loop::{LaneMode, Loop, LoopSetup, PassReport, WorktreeOutcome};
use osq_kernel_storage::timestamp_ms;
use pass_support::{done, git, scratch, write_file};

/// The change folder `001-a` and its branch.
const A: &str = "001-a";
/// A branch with no worktree and no approved change.
const X: &str = "009-x";
/// A seal core reads.
const SEAL: &str = concat!(
    "sha256:",
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
);

/// A fixed time the tests pass at.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// One command the test `run` feature lists.
fn commands() -> Vec<Command> {
    vec![Command::new("run", "runs a task", "")]
}

/// A `run` feature that marks its task done in the worktree the root names.
struct RunFeature;

impl Feature for RunFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "run"
    }

    /// The `run` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Marks the task done in the rebuilt worktree.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().cloned().unwrap_or_default();
        let task = invocation.args.get(1).cloned().unwrap_or_default();
        let record = invocation.root.join(".run").join("worktree");
        let worktree = fs::read_to_string(record).expect("the worktree record reads");
        let changes = PathBuf::from(worktree.trim()).join("openspec/changes");
        let change = fs::read_dir(changes)
            .expect("the changes folder is read")
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .find(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with(&id))
            })
            .expect("the change folder exists");
        done(&change, &task);
        Ok(Output::text(""))
    }
}

/// The registry of the feature that finishes tasks.
fn run_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(RunFeature)]
}

/// A loop over one root with a registry and one-task lanes.
fn loop_for(root: &Path) -> Loop {
    Loop::new(LoopSetup {
        root: root.to_path_buf(),
        registry: run_registry,
        lane_mode: LaneMode::OneTask,
    })
}

/// One repository with `001-a`'s worktree and the `009-x` branch.
struct Fixture {
    /// The git repository and project root.
    repo: PathBuf,
    /// The worktree of `001-a`.
    worktree_a: PathBuf,
    /// The path approve gives `009-x`'s worktree.
    worktree_x: PathBuf,
}

/// Writes `osq.toml` with git on and the worktree root.
fn config_text(worktree_root: &Path) -> String {
    format!(
        "[vcs]\nenabled = true\nauthor = \"Osq Tester <tester@example.com>\"\nworktreeRoot = \"{}\"\n",
        worktree_root.display()
    )
}

/// Builds a repository with `001-a`'s worktree and the `009-x` branch.
fn build(name: &str) -> Fixture {
    let root = scratch("pass_worktrees", name);
    let repo = root.join("repo");
    let worktree_root = root.join("worktrees");
    fs::create_dir_all(&repo).expect("the repository folder is created");
    git(&repo, &["init", "-b", "main", "."]);
    write_file(&repo, "README.md", "base\n");
    write_file(&repo, "osq.toml", &config_text(&worktree_root));
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-m", "base"]);
    let name = repo
        .file_name()
        .expect("the repository has a folder name")
        .to_string_lossy()
        .into_owned();
    let parent = worktree_root.join(&name);
    let worktree_a = parent.join(A);
    let worktree_x = parent.join(X);
    add_worktree(&repo, &worktree_a, A);
    git(&repo, &["branch", &format!("osq/{X}"), "main"]);
    write_file(&repo, ".run/worktree", &worktree_a.to_string_lossy());
    Fixture {
        repo,
        worktree_a,
        worktree_x,
    }
}

/// Adds the worktree of `folder` and commits its approved change on its branch.
fn add_worktree(repo: &Path, path: &Path, folder: &str) {
    let branch = format!("osq/{folder}");
    let text = path.to_str().expect("the worktree path is UTF-8");
    git(repo, &["worktree", "add", text, "-b", &branch]);
    let change = format!("openspec/changes/{folder}");
    write_file(path, &format!("{change}/proposal.md"), "proposal\n");
    write_file(path, &format!("{change}/tasks/1.md"), "task\n");
    write_file(
        path,
        &format!("{change}/.run/approved"),
        &format!("{SEAL}\n"),
    );
    git(path, &["add", "-A"]);
    git(path, &["commit", "-m", &format!("approve {folder}")]);
}

/// The rebuilds one report says happened, in order.
fn rebuilds(report: &PassReport) -> Vec<(&str, WorktreeOutcome)> {
    report
        .worktrees
        .iter()
        .map(|rebuild| (rebuild.folder.as_str(), rebuild.outcome.clone()))
        .collect()
}

/// Asserts one report's rebuilt folders and outcomes, in order.
fn assert_rebuilds(report: &PassReport, expected: &[(&str, WorktreeOutcome)]) {
    assert_eq!(rebuilds(report), expected, "{report:?}");
}

/// The worktree of `001-a` was rebuilt at its old path and used by its lane.
///
/// Covers: rust-loop/pass-rebuilds-a-missing-worktree
#[test]
fn pass_rebuilds_a_missing_worktree() {
    let fixture = build("rebuild");
    fs::remove_dir_all(&fixture.worktree_a).expect("the worktree folder is removed");
    let mut loop_ = loop_for(&fixture.repo);

    let first = loop_.pass(now()).expect("the first pass runs");

    assert_rebuilds(
        &first,
        &[(A, WorktreeOutcome::Rebuilt), (X, WorktreeOutcome::NoSeal)],
    );
    let rebuilt = &first.worktrees[0];
    assert_eq!(rebuilt.path, fixture.worktree_a);
    assert_eq!(first.started, [A]);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    assert!(fixture.worktree_a.is_dir());
    assert!(
        fixture
            .worktree_a
            .join("openspec/changes/001-a/.run/done/1")
            .is_file()
    );
    let x = &first.worktrees[1];
    assert_eq!(x.path, fixture.worktree_x);

    let second = loop_.pass(now()).expect("the second pass runs");
    assert!(second.worktrees.is_empty(), "{second:?}");
}

/// A rebuild that stays the same is reported once, and is reported again
/// after its folder disappears from the branch list.
///
/// Covers: rust-loop/pass-rebuilds-a-missing-worktree
#[test]
fn pass_reports_a_rebuild_once() {
    let fixture = build("once");
    fs::remove_dir_all(&fixture.worktree_a).expect("the worktree folder is removed");
    let mut loop_ = loop_for(&fixture.repo);

    let first = loop_.pass(now()).expect("the first pass runs");
    assert_rebuilds(
        &first,
        &[(A, WorktreeOutcome::Rebuilt), (X, WorktreeOutcome::NoSeal)],
    );
    assert!(loop_.wait_lanes(Duration::from_secs(10)));

    let second = loop_.pass(now()).expect("the second pass runs");
    assert!(second.worktrees.is_empty(), "{second:?}");

    fs::remove_dir_all(&fixture.worktree_a).expect("the worktree folder is removed again");
    let third = loop_.pass(now()).expect("the third pass runs");
    assert_rebuilds(&third, &[(A, WorktreeOutcome::Rebuilt)]);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));

    git(&fixture.repo, &["branch", "-D", &format!("osq/{X}")]);
    let fourth = loop_.pass(now()).expect("the fourth pass runs");
    assert!(fourth.worktrees.is_empty(), "{fourth:?}");

    git(&fixture.repo, &["branch", &format!("osq/{X}"), "main"]);
    let fifth = loop_.pass(now()).expect("the fifth pass runs");
    assert_rebuilds(&fifth, &[(X, WorktreeOutcome::NoSeal)]);
}
