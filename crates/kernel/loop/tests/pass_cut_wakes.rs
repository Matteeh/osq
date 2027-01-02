//! Proves a finished cut wakes a running loop and a failed cut waits for the
//! poll.

mod pass_support;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use osq_core::{Command, Feature, FeatureError, Invocation, Output};
use osq_kernel_loop::{LaneMode, Loop, LoopSetup, PassReport, Registry, SystemClock, Wake};
use pass_support::{git, repository, scratch, write_file};

/// One command the test `approve` feature lists.
fn commands() -> Vec<Command> {
    vec![Command::new(
        "approve",
        "lint, hash, and approve change folders",
        "<id> [--base-ok] [--ignore-dirty]",
    )]
}

/// An `approve` feature that gives an `Output`.
struct ApproveFeature;

impl Feature for ApproveFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "approve"
    }

    /// The `approve` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Gives an empty `Output`.
    fn run(&self, _invocation: &Invocation) -> Result<Output, FeatureError> {
        Ok(Output::text(""))
    }
}

/// An `approve` feature that fails.
struct FailingApproveFeature;

impl Feature for FailingApproveFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "approve"
    }

    /// The `approve` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Fails the cut.
    fn run(&self, _invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::failed("approve", "the cut failed"))
    }
}

/// The registry of the feature that gives an `Output`.
fn ok_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(ApproveFeature)]
}

/// The registry of the feature that fails.
fn fail_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(FailingApproveFeature)]
}

/// Commits every changed file in one tree.
fn commit(tree: &Path, message: &str) {
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-m", message]);
}

/// Creates a branch with the given files, then removes its worktree.
fn commit_branch(root: &Path, branch: &str, files: &[(&str, &str)]) {
    let suffix = branch.replace('/', "-");
    let path = root
        .parent()
        .expect("the scratch root has a parent")
        .join(format!(
            "{}-{suffix}-worktree",
            root.file_name()
                .expect("the scratch root has a name")
                .to_string_lossy()
        ));
    let _ = fs::remove_dir_all(&path);
    let text = path.to_str().expect("the worktree path is UTF-8");
    git(root, &["worktree", "add", text, "-b", branch]);
    for (relative, contents) in files {
        write_file(&path, relative, contents);
    }
    commit(&path, branch);
    git(root, &["worktree", "remove", "--force", text]);
}

/// One built repository and the stacked root it points at.
struct Case {
    /// The project root.
    root: PathBuf,
    /// The stacked approvals root.
    stacked: PathBuf,
}

/// Builds a scratch repository with git on, `pollSeconds`, the archived
/// `001-a` approval on its branch and no stacked copy yet.
fn build_case(row: &str, poll_seconds: u64) -> Case {
    let root = scratch("pass_cut_wakes", row);
    let trees = root
        .parent()
        .expect("the scratch root has a parent")
        .join(format!("{row}-trees"));
    let _ = fs::remove_dir_all(&trees);
    let osq_toml = format!(
        "[vcs]\nenabled = true\nauthor = \"Test <test@example.com>\"\nworktreeRoot = \"{}\"\n\n[watch]\npollSeconds = {poll_seconds}\n",
        trees.display()
    );
    repository(&root, &[("osq.toml", &osq_toml)]);
    commit_branch(
        &root,
        "osq/001-a",
        &[("openspec/changes/archive/001-a/.run/approved", "sha256:1\n")],
    );
    let name = root
        .file_name()
        .expect("the scratch root has a name")
        .to_string_lossy();
    let stacked = trees.join(name.as_ref()).join(".stacked");
    Case { root, stacked }
}

/// Writes one stacked approval's change copy, stacked on `stacked_on`.
fn stacked_copy(case: &Case, folder: &str, stacked_on: &str) {
    let copy = case
        .stacked
        .join(folder)
        .join("openspec")
        .join("changes")
        .join(folder);
    write_file(&copy, ".run/approved", "sha256:1\n");
    write_file(&copy, ".run/stacked-on", stacked_on);
}

/// Runs `Loop::run` until a report takes a lane, giving the time from the
/// first `until` call to that call.
fn time_to_lane(root: &Path, registry: Registry) -> Duration {
    let root = root.to_path_buf();
    let (sender, receiver) = mpsc::channel();
    let thread = thread::spawn(move || {
        let mut loop_ = Loop::new(LoopSetup {
            root,
            registry,
            lane_mode: LaneMode::OneTask,
        });
        let mut wake = Wake::new();
        let mut first: Option<Instant> = None;
        let mut elapsed = Duration::ZERO;
        let mut found = false;
        let mut until = |report: &PassReport| {
            let start = *first.get_or_insert_with(Instant::now);
            if report.lanes.is_empty() {
                false
            } else {
                elapsed = start.elapsed();
                found = true;
                true
            }
        };
        let outcome = loop_.run(&mut wake, &SystemClock, &mut until);
        let _ = sender.send((outcome.map_err(|error| error.to_string()), elapsed, found));
    });
    let (outcome, elapsed, found) = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("a report takes a lane");
    thread.join().expect("the run thread ends");
    assert!(outcome.is_ok(), "the run ends: {outcome:?}");
    assert!(found, "a report takes a lane");
    elapsed
}

/// Proves a finished cut wakes a running loop before its poll.
///
/// Covers: rust-loop/a-finished-cut-wakes-the-loop
#[test]
fn a_finished_cut_wakes_the_loop() {
    let case = build_case("wakes", 30);
    stacked_copy(&case, "002-b", "001-a sha256:1\n");
    let elapsed = time_to_lane(&case.root, ok_registry);
    assert!(
        elapsed < Duration::from_secs(20),
        "a finished cut wakes the loop: {elapsed:?}"
    );
}

/// Proves a failed cut waits for the poll before its lane is taken.
///
/// Covers: rust-loop/a-failed-cut-waits-for-the-poll
#[test]
fn a_failed_cut_waits_for_the_poll() {
    let case = build_case("fails", 2);
    stacked_copy(&case, "002-b", "001-a sha256:1\n");
    let elapsed = time_to_lane(&case.root, fail_registry);
    assert!(
        elapsed >= Duration::from_secs(1),
        "a failed cut waits for the poll: {elapsed:?}"
    );
}
