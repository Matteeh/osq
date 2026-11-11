//! Proves the loop starts one land lane for the next auto archived change.

mod pass_support;

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use osq_core::{Command, Feature, FeatureError, Invocation, Output};
use osq_kernel_loop::{LaneOutcome, Loop, LoopSetup, PassReport, Registry};
use osq_kernel_storage::timestamp_ms;
use pass_support::{
    approved, change_with_tasks, git, osq_worktree, pause, read_change_events, repository, scratch,
    write_file,
};

/// The `osq.toml` that turns git on.
const GIT_ON: &str = "[vcs]\nenabled = true\nauthor = \"Test <test@example.com>\"\n";

/// The `osq.toml` that turns git off.
const GIT_OFF: &str = "[vcs]\nenabled = false\n";

/// The proposal of the change `main` holds as landed.
const LANDED: &str = "---\ntitle: \"Landed\"\n---\n";

/// The file the test `land` feature records each call in.
const CALLS: &str = ".run/land-calls";

/// The file whose presence makes the test `land` feature fail.
const FAIL: &str = ".run/land-fails";

/// A time after the fixed test time, so a pause holds starts.
const LATER: &str = "2026-11-04T11:00:00.000Z";

/// Every worktree change row of "Candidates by worktree".
const ROWS: &[&str] = &[
    "002-auto",
    "003-manual",
    "004-plain",
    "005-stopped",
    "006-waits",
    "007-stacked",
    "008-active",
    "010-merged",
];

/// A fixed time the tests pass at.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// One command the test land feature lists.
fn commands() -> Vec<Command> {
    vec![Command::new("land", "lands a change", "")]
}

/// Appends one id to the root's call record.
fn record(root: &Path, id: &str) {
    let path = root.join(CALLS);
    fs::create_dir_all(path.parent().expect("the record has a folder"))
        .expect("the record folder is created");
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the record is opened");
    writeln!(file, "{id}").expect("the call is recorded");
}

/// The ids the root's call record holds, in order.
fn calls(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join(CALLS))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// A `land` feature that records its id and fails while the marker exists.
struct LandFeature;

impl Feature for LandFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "land"
    }

    /// The `land` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Records the id, then fails while the marker exists.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().cloned().unwrap_or_default();
        record(&invocation.root, &id);
        if invocation.root.join(FAIL).exists() {
            Err(FeatureError::failed("land", "no"))
        } else {
            Ok(Output::text(""))
        }
    }
}

/// A `land` feature that records its id and panics.
struct PanicLandFeature;

impl Feature for PanicLandFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "land"
    }

    /// The `land` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Records the id and panics.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().cloned().unwrap_or_default();
        record(&invocation.root, &id);
        panic!("boom");
    }
}

/// The registry of the feature that lands or fails.
fn land_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(LandFeature)]
}

/// The registry of the feature that panics.
fn panic_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(PanicLandFeature)]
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

/// The proposal of one row folder.
fn proposal_for(folder: &str) -> &'static str {
    match folder {
        "002-auto" => "---\ntitle: \"002\"\nland: auto\n---\n",
        "003-manual" => "---\ntitle: \"003\"\nland: manual\n---\n",
        "006-waits" => "---\ntitle: \"006\"\ndepends_on: [\"001\", \"002\", \"009\"]\n---\n",
        _ => "---\ntitle: \"A change\"\n---\n",
    }
}

/// Commits every change in one tree.
fn commit(tree: &Path, message: &str) {
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-m", message]);
}

/// Writes one row's change folder and commits it on its worktree branch.
fn add_row(root: &Path, folder: &str) -> PathBuf {
    let tree = osq_worktree(root, folder);
    let relative = if folder == "008-active" {
        format!("openspec/changes/{folder}")
    } else {
        format!("openspec/changes/archive/{folder}")
    };
    write_file(
        &tree,
        &format!("{relative}/proposal.md"),
        proposal_for(folder),
    );
    match folder {
        "005-stopped" => write_file(
            &tree,
            &format!("{relative}/.run/regressed/change.md"),
            "---\nreason: sync_failed\n---\n",
        ),
        "007-stacked" => write_file(
            &tree,
            &format!("{relative}/.run/stacked-on"),
            "001-landed sha256:0\n002-auto sha256:0\n",
        ),
        _ => {}
    }
    commit(&tree, folder);
    if folder == "010-merged" {
        write_file(
            root,
            &format!("{relative}/proposal.md"),
            proposal_for(folder),
        );
        commit(root, "main holds the change");
    }
    tree
}

/// One built repository with the worktree path of every row.
struct Case {
    /// The project root.
    root: PathBuf,
    /// Each row folder with its worktree path.
    trees: Vec<(String, PathBuf)>,
}

impl Case {
    /// The worktree path of one row folder.
    fn tree(&self, folder: &str) -> &Path {
        self.trees
            .iter()
            .find(|(name, _)| name == folder)
            .map(|(_, path)| path.as_path())
            .expect("the row has a worktree")
    }
}

/// Builds the repository of "Candidates by worktree".
fn build_case(row: &str) -> Case {
    let root = scratch("pass_land", row);
    repository(
        &root,
        &[
            ("osq.toml", GIT_ON),
            ("openspec/changes/archive/001-landed/proposal.md", LANDED),
        ],
    );
    let trees = ROWS
        .iter()
        .map(|folder| {
            let tree = add_row(&root, folder);
            ((*folder).to_owned(), tree)
        })
        .collect();
    Case { root, trees }
}

/// Proves every row of "Pass lands one auto change at a time".
///
/// Covers: rust-loop/pass-lands-one-auto-change-at-a-time
#[test]
fn pass_lands_one_auto_change_at_a_time() {
    let case = build_case("one-at-a-time");
    let mut loop_ = loop_for(&case.root, land_registry);

    let first = loop_.pass(now()).expect("the first pass runs");
    assert_eq!(first.started, ["002-auto"]);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    assert_eq!(calls(&case.root), ["002"]);

    write_file(&case.root, FAIL, "");
    let second = loop_.pass(now()).expect("the second pass runs");
    assert_eq!(second.started, ["004-plain"]);
    assert_eq!(outcome_for(&second, "002-auto"), &LaneOutcome::Finished);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    assert_eq!(calls(&case.root), ["002", "004"]);

    let third = loop_.pass(now()).expect("the third pass runs");
    assert_eq!(third.started, Vec::<String>::new());
    assert_eq!(
        outcome_for(&third, "004-plain"),
        &LaneOutcome::Failed("land failed: no".to_owned())
    );
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    assert_eq!(calls(&case.root), ["002", "004"]);

    fs::remove_file(case.root.join(FAIL)).expect("the fail marker is removed");
    write_file(&case.root, "moved.txt", "moved\n");
    commit(&case.root, "move main");
    let fourth = loop_.pass(now()).expect("the fourth pass runs");
    assert_eq!(fourth.started, ["002-auto"]);
    assert_eq!(fourth.lanes, Vec::new());
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    assert_eq!(calls(&case.root), ["002", "004", "002"]);

    let fifth = loop_.pass(now()).expect("the fifth pass runs");
    assert_eq!(outcome_for(&fifth, "002-auto"), &LaneOutcome::Finished);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    for folder in ["003-manual", "005-stopped", "006-waits", "007-stacked"] {
        assert!(
            !read_change_events(case.tree(folder)).contains("lane_failed"),
            "{folder}"
        );
    }
}

/// Proves a passed land starts even while a pause holds starts.
///
/// Covers: rust-loop/land-starts-while-starts-are-held
#[test]
fn land_starts_while_starts_are_held() {
    let case = build_case("starts-held");
    let change = change_with_tasks(&case.root, "011-b", 1);
    approved(&change);
    pause(&change, "1", LATER);
    let mut loop_ = loop_for(&case.root, land_registry);

    let report = loop_.pass(now()).expect("the pass runs");

    assert!(report.holds.starts_held());
    assert_eq!(report.started, ["002-auto"]);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    assert_eq!(calls(&case.root), ["002"]);
}

/// Proves a panicking land lane reports once and leaves the thread calm.
///
/// Covers: rust-loop/land-lane-that-panics
#[test]
fn land_lane_that_panics() {
    let case = build_case("panic");
    let mut loop_ = loop_for(&case.root, panic_registry);

    let first = loop_.pass(now()).expect("the first pass runs");
    assert_eq!(first.started, ["002-auto"]);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    let second = loop_.pass(now()).expect("the second pass runs");

    match outcome_for(&second, "002-auto") {
        LaneOutcome::Failed(message) => assert!(message.contains("boom"), "{message}"),
        LaneOutcome::Finished => panic!("002-auto failed"),
    }
}

/// Proves a pass with git off starts no land.
///
/// Covers: rust-loop/pass-with-git-off-lands-nothing
#[test]
fn pass_with_git_off_lands_nothing() {
    let root = scratch("pass_land", "git-off");
    write_file(&root, "osq.toml", GIT_OFF);
    write_file(
        &root,
        "openspec/changes/archive/001-a/proposal.md",
        "---\ntitle: \"a\"\nland: auto\n---\n",
    );
    let mut loop_ = loop_for(&root, land_registry);

    let report = loop_.pass(now()).expect("the pass runs");

    assert_eq!(report.started, Vec::<String>::new());
    assert_eq!(calls(&root), Vec::<String>::new());
}
