//! Proves a pass starts one cut lane per stacked approval that may cut or
//! must halt, and none with git off or a live lane.

mod pass_support;

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use osq_core::{Command, Feature, FeatureError, Invocation, Output};
use osq_kernel_loop::{LaneOutcome, Loop, LoopSetup, PassReport, Registry};
use osq_kernel_storage::timestamp_ms;
use pass_support::{copy_tree, git, repository, scratch, write_file};

/// The file the test `approve` feature records each call in.
const CALLS: &str = ".run/approve-calls";

/// The file that releases a blocked `approve` call.
const RELEASE: &str = ".run/approve-release";

/// A fixed time the tests pass at.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// One command the test `approve` feature lists.
fn commands() -> Vec<Command> {
    vec![Command::new(
        "approve",
        "lint, hash, and approve change folders",
        "<id> [--base-ok] [--ignore-dirty]",
    )]
}

/// Appends one call's arguments to the root's record.
fn record(root: &Path, args: &[String]) {
    let path = root.join(CALLS);
    fs::create_dir_all(path.parent().expect("the record has a folder"))
        .expect("the record folder is created");
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the record is opened");
    writeln!(file, "{}", args.join(" ")).expect("the call is recorded");
}

/// The calls the root's record holds, in order.
fn calls(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join(CALLS))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Waits until the root's record holds at least `count` calls.
fn wait_until_calls(root: &Path, count: usize) {
    for _ in 0..2_000 {
        if calls(root).len() >= count {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the record holds {count} calls");
}

/// A `approve` feature that records its arguments.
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

    /// Records the arguments and succeeds.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        record(&invocation.root, &invocation.args);
        Ok(Output::text(""))
    }
}

/// An `approve` feature that records its arguments and blocks until released.
struct BlockingApproveFeature;

impl Feature for BlockingApproveFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "approve"
    }

    /// The `approve` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Records the arguments, then waits for the test's release file.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        record(&invocation.root, &invocation.args);
        wait_for_release(&invocation.root);
        Ok(Output::text(""))
    }
}

/// Waits a bounded time for the root's release file.
fn wait_for_release(root: &Path) {
    let release = root.join(RELEASE);
    for _ in 0..2_000 {
        if release.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The registry of the recording feature.
fn approve_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(ApproveFeature)]
}

/// The registry of the blocking feature.
fn blocking_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(BlockingApproveFeature)]
}

/// A loop over one root with a registry and one-task lanes.
fn loop_for(root: &Path, registry: Registry) -> Loop {
    Loop::new(LoopSetup {
        root: root.to_path_buf(),
        registry,
        lane_mode: osq_kernel_loop::LaneMode::OneTask,
    })
}

/// Finds one lane's outcome in a report.
fn outcome_for<'a>(report: &'a PassReport, folder: &str) -> &'a LaneOutcome {
    &report
        .lanes
        .iter()
        .find(|lane| lane.folder == folder)
        .unwrap_or_else(|| panic!("{folder} has a lane report"))
        .outcome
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

/// Builds the scratch repository of "Pass cuts stacked approvals".
fn build_case(row: &str, enabled: bool) -> Case {
    let root = scratch("pass_stacked", row);
    let trees = root
        .parent()
        .expect("the scratch root has a parent")
        .join(format!("{row}-trees"));
    let _ = fs::remove_dir_all(&trees);
    let osq_toml = format!(
        "[vcs]\nenabled = {enabled}\nauthor = \"Test <test@example.com>\"\nworktreeRoot = \"{}\"\n",
        trees.display()
    );
    repository(&root, &[("osq.toml", &osq_toml)]);
    commit_branch(
        &root,
        "osq/001-a",
        &[("openspec/changes/archive/001-a/.run/approved", "sha256:1\n")],
    );
    commit_branch(
        &root,
        "osq/009-z",
        &[("openspec/changes/009-z/.run/approved", "sha256:9\n")],
    );
    let name = root
        .file_name()
        .expect("the scratch root has a name")
        .to_string_lossy();
    let stacked = trees.join(name.as_ref()).join(".stacked");
    Case { root, stacked }
}

/// Writes one stacked approval's change copy.
fn stacked_copy(case: &Case, folder: &str, stacked_on: Option<&str>, regressed: bool) {
    let copy = case
        .stacked
        .join(folder)
        .join("openspec")
        .join("changes")
        .join(folder);
    write_file(&copy, ".run/approved", "sha256:1\n");
    if let Some(text) = stacked_on {
        write_file(&copy, ".run/stacked-on", text);
    }
    if regressed {
        write_file(
            &copy,
            ".run/regressed/change.md",
            "---\nreason: sync_failed\n---\n",
        );
    }
}

/// The fixtures folder every test binary reads.
fn fixture_repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("repo")
}

/// Proves every stacked approval a pass may cut or must halt gets one lane.
///
/// Covers: rust-loop/pass-cuts-stacked-approvals
#[test]
fn pass_cuts_stacked_approvals() {
    let case = build_case("cuts", true);
    stacked_copy(&case, "002-b", Some("001-a sha256:1\n"), false);
    stacked_copy(&case, "003-c", Some("009-z sha256:9\n"), false);
    stacked_copy(&case, "004-d", Some("001-a sha256:7\n"), false);
    stacked_copy(&case, "005-e", Some("001-a sha256:1\n"), true);
    stacked_copy(&case, "006-f", None, false);
    stacked_copy(&case, "x-y", Some("001-a sha256:1\n"), false);
    let mut loop_ = loop_for(&case.root, approve_registry);

    let first = loop_.pass(now()).expect("the first pass runs");
    assert_eq!(first.started, ["002-b", "004-d", "x-y"]);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    let mut seen = calls(&case.root);
    seen.sort();
    assert_eq!(seen, ["002 --cut", "004 --cut", "x-y --cut"]);

    let second = loop_.pass(now()).expect("the second pass runs");
    assert_eq!(second.started, ["002-b", "004-d", "x-y"]);
    assert_eq!(outcome_for(&second, "002-b"), &LaneOutcome::Finished);
    assert_eq!(outcome_for(&second, "004-d"), &LaneOutcome::Finished);
    assert_eq!(outcome_for(&second, "x-y"), &LaneOutcome::Finished);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
}

/// Proves a pass with git off starts no cut and calls no approve.
///
/// Covers: rust-loop/no-cuts-with-git-off
#[test]
fn no_cuts_with_git_off() {
    let fixture = scratch("pass_stacked", "git-off-fixture");
    copy_tree(&fixture_repo(), &fixture);
    let mut loop_ = loop_for(&fixture, approve_registry);
    let report = loop_.pass(now()).expect("the fixture's pass runs");
    assert!(!report.started.iter().any(|folder| folder == "002-b"));
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    assert!(!fixture.join(CALLS).exists(), "approve is never called");

    let case = build_case("git-off-repo", false);
    stacked_copy(&case, "002-b", Some("001-a sha256:1\n"), false);
    stacked_copy(&case, "004-d", Some("001-a sha256:7\n"), false);
    let mut loop_ = loop_for(&case.root, approve_registry);
    let report = loop_.pass(now()).expect("the repository's pass runs");
    assert_eq!(report.started, Vec::<String>::new());
    assert!(!case.root.join(CALLS).exists(), "approve is never called");
}

/// Proves a live cut lane is not started a second time.
///
/// Covers: rust-loop/a-live-cut-lane-is-not-started-twice
#[test]
fn a_live_cut_lane_is_not_started_twice() {
    let case = build_case("live", true);
    stacked_copy(&case, "002-b", Some("001-a sha256:1\n"), false);
    stacked_copy(&case, "004-d", Some("001-a sha256:7\n"), false);
    let mut loop_ = loop_for(&case.root, blocking_registry);

    let first = loop_.pass(now()).expect("the first pass runs");
    assert_eq!(first.started, ["002-b", "004-d"]);
    wait_until_calls(&case.root, 2);
    let second = loop_.pass(now()).expect("the second pass runs");
    assert_eq!(second.started, Vec::<String>::new());
    assert_eq!(calls(&case.root).len(), 2);

    write_file(&case.root, RELEASE, "");
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
}
