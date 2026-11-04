//! Proves the order of a pass's steps, its failed-lane record and its delivery.

mod pass_support;

use std::fs::{self, File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use osq_core::event::{LaneFailedData, RejectedData};
use osq_core::{
    Command, Envelope, Event, EventKind, Feature, FeatureError, Invocation, Output, event_line,
    parse_event_line,
};
use osq_kernel_loop::{LaneOutcome, Loop, LoopSetup, PassReport, PassStep, Registry};
use osq_kernel_storage::timestamp_ms;
use pass_support::{
    approved, change_with_tasks, dead, done, pause, read_change_events as events_of, scratch,
    write_file,
};

/// A fixed time the tests pass at.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// A time after the fixed test time, so a pause holds starts.
const LATER: &str = "2026-11-04T11:00:00.000Z";

/// A far time, so a pause holds starts on every timestamp row.
const FAR: &str = "9999-12-31T23:59:59.999Z";

/// One command a test feature lists.
fn commands() -> Vec<Command> {
    vec![Command::new("run", "runs a task", "")]
}

/// A `run` feature that marks its task done.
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

    /// Marks the task done.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().cloned().unwrap_or_default();
        let task = invocation.args.get(1).cloned().unwrap_or_default();
        let change = change_folder(&invocation.root, &id);
        done(&change, &task);
        Ok(Output::text(""))
    }
}

/// A `run` feature that panics.
struct PanicFeature;

impl Feature for PanicFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "run"
    }

    /// The `run` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Panics with the message the scenario names.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let _ = invocation;
        panic!("boom");
    }
}

/// A feature that records each `rejected` reaction under the root.
struct RejectFeature;

impl Feature for RejectFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "record"
    }

    /// A feature with no commands.
    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    /// Never runs a command.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }

    /// Reacts to `rejected` events.
    fn reacts_to(&self) -> Vec<EventKind> {
        vec![EventKind::Rejected]
    }

    /// Records the change folder a reaction belongs to.
    fn react(&self, reaction: &osq_core::Reaction<'_>) -> Result<Output, FeatureError> {
        let folder = reaction
            .change
            .file_name()
            .expect("the change folder has a name")
            .to_string_lossy();
        let path = reaction.root.join(".run").join("reactions");
        fs::create_dir_all(path.parent().expect("the record has a folder"))
            .expect("the record folder is created");
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("the reaction record is opened");
        writeln!(file, "{folder}").expect("the reaction is recorded");
        Ok(Output::text(""))
    }
}

/// The registry of the feature that finishes tasks.
fn run_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(RunFeature)]
}

/// The registry of the feature that panics.
fn panic_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(PanicFeature)]
}

/// The registry of the finishing and reacting features.
fn full_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(RunFeature), Box::new(RejectFeature)]
}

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

/// A loop over one root with a registry and one-task lanes.
fn loop_for(root: &Path, registry: Registry) -> Loop {
    Loop::new(LoopSetup {
        root: root.to_path_buf(),
        registry,
        lane_mode: osq_kernel_loop::LaneMode::OneTask,
    })
}

/// Builds one row's root and its optional held delivery lock.
fn build_row(row: &str) -> (PathBuf, Option<File>) {
    let root = scratch("pass_steps", row);
    let tasks = if row == "running" { 2 } else { 1 };
    let change = change_with_tasks(&root, "001-a", tasks);
    approved(&change);
    if row == "running" {
        done(&change, "1");
    }
    let lock = if row == "busy" {
        let path = change.join(".run").join("delivery.lock");
        fs::create_dir_all(path.parent().expect("the lock has a folder"))
            .expect("the run folder is created");
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .expect("the lock file is opened");
        file.lock().expect("the test holds the lock");
        Some(file)
    } else {
        None
    };
    match row {
        "held" => {
            let other = change_with_tasks(&root, "002-b", 1);
            approved(&other);
            pause(&other, "1", LATER);
        }
        "dead" => dead(&change, "1"),
        _ => {}
    }
    (root, lock)
}

/// Finds one change's outcome.
fn outcome_for<'a>(report: &'a PassReport, folder: &str) -> &'a LaneOutcome {
    &report
        .lanes
        .iter()
        .find(|lane| lane.folder == folder)
        .unwrap_or_else(|| panic!("{folder} has a lane report"))
        .outcome
}

/// Proves every row of "Pass steps".
///
/// Covers: rust-loop/pass-steps
#[test]
fn pass_steps() {
    let rows = [
        ("ready", vec!["001-a"], Vec::<&str>::new(), vec!["001-a"]),
        ("running", vec!["001-a"], Vec::new(), vec!["001-a"]),
        ("held", Vec::new(), Vec::new(), Vec::new()),
        ("busy", Vec::new(), vec!["001-a"], Vec::new()),
        ("dead", Vec::new(), Vec::new(), Vec::new()),
    ];
    for (row, started, busy, lanes) in rows {
        let (root, _lock) = build_row(row);
        let mut loop_ = loop_for(&root, run_registry);

        let first = loop_.pass(now()).expect("the first pass runs");
        assert_eq!(
            first.steps,
            [
                PassStep::Housekeeping,
                PassStep::Holds,
                PassStep::Schedule,
                PassStep::Deliver,
            ],
            "{row}"
        );
        assert_eq!(first.started, started, "{row}");
        assert_eq!(first.busy, busy, "{row}");
        assert!(loop_.wait_lanes(Duration::from_secs(10)), "{row}");
        let second = loop_.pass(now()).expect("the second pass runs");

        let seen: Vec<&str> = second
            .lanes
            .iter()
            .map(|lane| lane.folder.as_str())
            .collect();
        assert_eq!(seen, lanes, "{row}");
        if row == "ready" || row == "running" {
            assert_eq!(
                outcome_for(&second, "001-a"),
                &LaneOutcome::Finished,
                "{row}"
            );
        }
    }
}

/// Proves a failed lane is recorded once with its message.
///
/// Covers: rust-loop/pass-records-a-failed-lane
#[test]
fn pass_records_a_failed_lane() {
    let root = scratch("pass_steps", "failed-lane");
    let change = change_with_tasks(&root, "001-a", 1);
    approved(&change);
    let mut loop_ = loop_for(&root, panic_registry);

    let first = loop_.pass(now()).expect("the first pass runs");
    assert_eq!(first.started, ["001-a"]);
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
    pause(&change, "1", LATER);
    let second = loop_.pass(now()).expect("the second pass runs");

    match outcome_for(&second, "001-a") {
        LaneOutcome::Failed(message) => assert!(message.contains("boom"), "{message}"),
        LaneOutcome::Finished => panic!("001-a failed"),
    }
    let lines = lane_failed_lines(&change);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].0, "2026-11-04T10:00:00.000Z");
    assert!(lines[0].1.contains("boom"));
}

/// The timestamps and messages of one change's `lane_failed` lines.
fn lane_failed_lines(change: &Path) -> Vec<(String, String)> {
    events_of(change)
        .lines()
        .filter_map(|line| match parse_event_line(line) {
            Ok(Envelope {
                timestamp,
                event: Event::LaneFailed(LaneFailedData { message }),
            }) => Some((timestamp, message)),
            _ => None,
        })
        .collect()
}

/// Proves the failed-lane timestamp follows the fixed UTC form across dates.
#[test]
fn failed_lane_timestamps() {
    let rows = [
        (
            timestamp_ms("2026-11-04T10:00:00.000Z"),
            "2026-11-04T10:00:00.000Z",
        ),
        (
            timestamp_ms("2026-11-04T10:30:00.000Z"),
            "2026-11-04T10:30:00.000Z",
        ),
        (
            timestamp_ms("2024-02-29T23:59:59.999Z"),
            "2024-02-29T23:59:59.999Z",
        ),
        (
            timestamp_ms("1969-12-31T23:59:59.999Z"),
            "1969-12-31T23:59:59.999Z",
        ),
        (
            timestamp_ms("2000-02-29T00:00:00.000Z"),
            "2000-02-29T00:00:00.000Z",
        ),
        (
            timestamp_ms("1900-03-01T00:00:00.000Z"),
            "1900-03-01T00:00:00.000Z",
        ),
        (
            timestamp_ms("2000-01-01T00:00:00.000Z"),
            "2000-01-01T00:00:00.000Z",
        ),
        (
            timestamp_ms("1600-03-01T00:00:00.000Z"),
            "1600-03-01T00:00:00.000Z",
        ),
        (Some(-62_167_219_200_000), "0000-01-01T00:00:00.000Z"),
    ];
    for (index, (at, stamp)) in rows.into_iter().enumerate() {
        let row = format!("timestamp-{index}");
        let root = scratch("pass_steps", &row);
        let change = change_with_tasks(&root, "001-a", 1);
        approved(&change);
        let mut loop_ = loop_for(&root, panic_registry);
        let at = at.expect("the row's stamp is fixed-form");

        loop_.pass(at).expect("the first pass runs");
        assert!(loop_.wait_lanes(Duration::from_secs(10)), "{stamp}");
        pause(&change, "1", FAR);
        loop_.pass(at).expect("the second pass runs");

        let lines = lane_failed_lines(&change);
        assert_eq!(lines.len(), 1, "{stamp}");
        assert_eq!(lines[0].0, stamp, "{stamp}");
    }
}

/// Proves delivery runs even when a pause holds starts.
///
/// Covers: rust-loop/pass-delivers-while-held
#[test]
fn pass_delivers_while_held() {
    let root = scratch("pass_steps", "delivers-while-held");
    let first = change_with_tasks(&root, "001-a", 1);
    approved(&first);
    write_file(
        &first,
        ".run/events/change.jsonl",
        &format!(
            "{}\n",
            event_line(&Envelope {
                timestamp: "2026-11-04T09:00:00.000Z".to_owned(),
                event: Event::Rejected(RejectedData {
                    reason: "no".to_owned(),
                }),
            })
        ),
    );
    let other = change_with_tasks(&root, "002-b", 1);
    approved(&other);
    pause(&other, "1", LATER);
    let mut loop_ = loop_for(&root, full_registry);

    let report = loop_.pass(now()).expect("the pass runs");

    assert_eq!(report.started, Vec::<String>::new());
    assert_eq!(report.lanes, Vec::new());
    let reactions = fs::read_to_string(root.join(".run").join("reactions"))
        .expect("the reaction record is read");
    assert_eq!(reactions, "001-a\n");
    assert!(!first.join(".run/done/1").exists());
}

/// Proves housekeeping takes a lane report even when the caller did not wait.
///
/// Covers: rust-loop/pass-steps
#[test]
fn pass_takes_reports_without_waiting() {
    let root = scratch("pass_steps", "reports-without-wait");
    let change = change_with_tasks(&root, "001-a", 1);
    approved(&change);
    let mut loop_ = loop_for(&root, run_registry);

    loop_.pass(now()).expect("the first pass starts the lane");
    let mut reported = None;
    for _ in 0..1_000 {
        let report = loop_.pass(now()).expect("a housekeeping pass runs");
        if let Some(lane) = report.lanes.first() {
            reported = Some(lane.clone());
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }

    let lane = reported.expect("the lane report is taken without wait_lanes");
    assert_eq!(lane.folder, "001-a");
    assert_eq!(lane.outcome, LaneOutcome::Finished);
}
