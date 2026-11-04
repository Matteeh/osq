//! Proves the loop's lanes by mode, their stop rule and their panic handling.

mod pass_support;

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use osq_core::{Command, Feature, FeatureError, Invocation, Output};
use osq_kernel_loop::{LaneMode, LaneOutcome, Loop, LoopSetup, PassReport, Registry};
use osq_kernel_storage::timestamp_ms;
use pass_support::{approved, change_with_tasks, dead, done, pause, scratch};

/// The file a test lane writes each task it runs to.
const RUNS: &str = ".run/lane-runs";

/// A fixed time the tests read and pass at.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// A time after the fixed test time, so a pause holds starts.
const LATER: &str = "2026-11-04T11:00:00.000Z";

/// The change folder whose name starts with a change id.
fn change_folder(root: &Path, id: &str) -> PathBuf {
    fs::read_dir(root.join("openspec").join("changes"))
        .expect("the changes folder is read")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(id))
        })
        .expect("the change folder exists")
}

/// Appends a task to the root's run record.
fn record(root: &Path, task: &str) {
    let path = root.join(RUNS);
    fs::create_dir_all(path.parent().expect("the record has a folder"))
        .expect("the record folder is created");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the run record is opened");
    writeln!(file, "{task}").expect("the task is recorded");
}

/// The tasks the root's record holds, in order.
fn runs(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join(RUNS))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// One command every test feature lists.
fn commands() -> Vec<Command> {
    vec![Command::new("run", "runs a task", "")]
}

/// A `run` feature that marks each task done and records it.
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

    /// Marks the task done and records it.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().cloned().unwrap_or_default();
        let task = invocation.args.get(1).cloned().unwrap_or_default();
        let change = change_folder(&invocation.root, &id);
        record(&invocation.root, &task);
        done(&change, &task);
        Ok(Output::text(""))
    }
}

/// A `run` feature that finishes task 1 and leaves task 2 dead.
struct StopFeature;

impl Feature for StopFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "run"
    }

    /// The `run` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Finishes task 1 and marks task 2 dead.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().cloned().unwrap_or_default();
        let task = invocation.args.get(1).cloned().unwrap_or_default();
        let change = change_folder(&invocation.root, &id);
        record(&invocation.root, &task);
        if task == "2" {
            dead(&change, "2");
        } else {
            done(&change, &task);
        }
        Ok(Output::text(""))
    }
}

/// A `run` feature that writes an expired pause and then finishes its task.
struct HoldFeature;

impl Feature for HoldFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "run"
    }

    /// The `run` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Records the task, writes an expired pause, and marks it done.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().cloned().unwrap_or_default();
        let task = invocation.args.get(1).cloned().unwrap_or_default();
        let change = change_folder(&invocation.root, &id);
        record(&invocation.root, &task);
        pause(&change, "2", "1970-01-01T00:00:00.002Z");
        done(&change, &task);
        Ok(Output::text(""))
    }
}

/// A `run` feature that panics for `001-a` and finishes every other change.
struct MixedFeature;

impl Feature for MixedFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "run"
    }

    /// The `run` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Panics for task 1 of `001-a`, otherwise marks the task done.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().cloned().unwrap_or_default();
        let task = invocation.args.get(1).cloned().unwrap_or_default();
        assert!(id != "001", "boom");
        let change = change_folder(&invocation.root, &id);
        record(&invocation.root, &task);
        done(&change, &task);
        Ok(Output::text(""))
    }
}

/// The registry of the feature that finishes tasks.
fn run_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(RunFeature)]
}

/// The registry of the feature whose second task goes dead.
fn stop_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(StopFeature)]
}

/// The registry of the feature whose pause has already expired.
fn hold_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(HoldFeature)]
}

/// The registry of the feature that panics for `001-a`.
fn mixed_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(MixedFeature)]
}

/// A loop over one root with a registry and a lane mode.
fn loop_for(root: &Path, registry: Registry, mode: LaneMode) -> Loop {
    Loop::new(LoopSetup {
        root: root.to_path_buf(),
        registry,
        lane_mode: mode,
    })
}

/// Runs one pass, waits for its lanes, and runs the housekeeping pass.
fn two_passes(loop_: &mut Loop) -> (PassReport, PassReport) {
    let first = loop_.pass(now()).expect("the first pass runs");
    assert!(
        loop_.wait_lanes(Duration::from_secs(10)),
        "every lane reports"
    );
    let second = loop_.pass(now()).expect("the second pass runs");
    (first, second)
}

/// Finds one change's report.
fn report_for<'a>(report: &'a PassReport, folder: &str) -> &'a LaneOutcome {
    &report
        .lanes
        .iter()
        .find(|lane| lane.folder == folder)
        .unwrap_or_else(|| panic!("{folder} has a lane report"))
        .outcome
}

/// Proves every row of "Lanes by mode".
///
/// Covers: rust-loop/lanes-by-mode
#[test]
fn lanes_by_mode() {
    let rows = [
        (LaneMode::OneTask, "one-task", vec!["1"]),
        (LaneMode::UntilStopped, "until-stopped", vec!["1", "2", "3"]),
    ];
    for (mode, row, expected) in rows {
        let root = scratch("pass_lanes", row);
        let change = change_with_tasks(&root, "001-a", 3);
        approved(&change);
        let mut loop_ = loop_for(&root, run_registry, mode);

        let first = loop_.pass(now()).expect("the first pass runs");
        assert_eq!(first.started, ["001-a"], "{row}");
        assert!(loop_.wait_lanes(Duration::from_secs(10)), "{row}");
        if mode == LaneMode::OneTask {
            pause(&change, "2", LATER);
        }
        let second = loop_.pass(now()).expect("the second pass runs");

        assert_eq!(runs(&root), expected, "{row}");
        assert_eq!(second.lanes.len(), 1, "{row}");
        assert_eq!(
            report_for(&second, "001-a"),
            &LaneOutcome::Finished,
            "{row}"
        );
    }
}

/// Proves a lane stops when its next task does not finish.
///
/// Covers: rust-loop/lane-stops-when-a-task-does-not-finish
#[test]
fn lane_stops_when_a_task_does_not_finish() {
    let root = scratch("pass_lanes", "lane-stops");
    let change = change_with_tasks(&root, "001-a", 3);
    approved(&change);
    let mut loop_ = loop_for(&root, stop_registry, LaneMode::UntilStopped);

    let (_, second) = two_passes(&mut loop_);

    assert_eq!(runs(&root), ["1", "2"]);
    assert_eq!(report_for(&second, "001-a"), &LaneOutcome::Finished);
    assert!(change.join(".run/dead/2.md").is_file());
}

/// Proves a panic fails only its lane and the other lane still finishes.
///
/// Covers: rust-loop/panicking-lane
#[test]
fn panicking_lane() {
    let root = scratch("pass_lanes", "panicking-lane");
    let first = change_with_tasks(&root, "001-a", 1);
    approved(&first);
    let second = change_with_tasks(&root, "002-b", 1);
    approved(&second);
    let mut loop_ = loop_for(&root, mixed_registry, LaneMode::OneTask);

    let started = loop_.pass(now()).expect("the first pass runs");
    assert_eq!(started.started, ["001-a", "002-b"]);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    pause(&first, "1", LATER);
    let report = loop_.pass(now()).expect("the second pass runs");

    match report_for(&report, "001-a") {
        LaneOutcome::Failed(message) => assert!(message.contains("boom"), "{message}"),
        LaneOutcome::Finished => panic!("001-a failed"),
    }
    assert_eq!(report_for(&report, "002-b"), &LaneOutcome::Finished);
    assert!(second.join(".run/done/1").is_file());
}

/// Proves a lane keeps running when the only pause has already expired.
///
/// Covers: rust-loop/lanes-by-mode
#[test]
fn lane_continues_after_an_expired_pause() {
    let root = scratch("pass_lanes", "expired-pause");
    let change = change_with_tasks(&root, "001-a", 2);
    approved(&change);
    let mut loop_ = loop_for(&root, hold_registry, LaneMode::UntilStopped);

    let (_, second) = two_passes(&mut loop_);

    assert_eq!(runs(&root), ["1", "2"]);
    assert_eq!(report_for(&second, "001-a"), &LaneOutcome::Finished);
}
