//! Proves a pass starts the autopilot lane when it may plan, reports a
//! failed autopilot lane, and never starts a second while one is live.

mod pass_support;

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use osq_core::{Command, Feature, FeatureError, Invocation, Output};
use osq_kernel_loop::{LaneOutcome, Loop, LoopSetup, PassReport, Registry};
use osq_kernel_storage::timestamp_ms;
use pass_support::{
    approved, change_with_tasks, pause, read_change_events, repository, scratch, write_file,
};

/// The `osq.toml` that lets autopilot start.
const ON: &str = "[autopilot]\nenabled = true\n[planner]\nharness = \"pi\"\nmodel = \"m\"\n[vcs]\nenabled = true\nauthor = \"Test <test@example.com>\"\n";

/// The file the test `queue` feature records each call in.
const CALLS: &str = ".run/queue-calls";

/// The file that releases a blocked `queue` call.
const RELEASE: &str = ".run/queue-release";

/// A fixed time the tests pass at.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// One command the test `queue` feature lists.
fn commands() -> Vec<Command> {
    vec![Command::new(
        "queue",
        "print the read-only brief queue projection",
        "[approve]",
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

/// A `queue` feature that records its arguments and succeeds.
struct QueueFeature;

impl Feature for QueueFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "queue"
    }

    /// The `queue` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Records the arguments and succeeds.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        record(&invocation.root, &invocation.args);
        Ok(Output::text(""))
    }
}

/// A `queue` feature that records its arguments and fails with `no`.
struct FailingQueueFeature;

impl Feature for FailingQueueFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "queue"
    }

    /// The `queue` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Records the arguments and fails.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        record(&invocation.root, &invocation.args);
        Err(FeatureError::failed("queue", "no"))
    }
}

/// A `queue` feature that records its arguments and panics with `boom`.
struct PanicQueueFeature;

impl Feature for PanicQueueFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "queue"
    }

    /// The `queue` command.
    fn commands(&self) -> Vec<Command> {
        commands()
    }

    /// Records the arguments and panics.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        record(&invocation.root, &invocation.args);
        panic!("boom");
    }
}

/// A `queue` feature that records its arguments and blocks until released.
struct BlockingQueueFeature;

impl Feature for BlockingQueueFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "queue"
    }

    /// The `queue` command.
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
fn queue_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(QueueFeature)]
}

/// The registry of the failing feature.
fn failing_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(FailingQueueFeature)]
}

/// The registry of the panicking feature.
fn panic_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(PanicQueueFeature)]
}

/// The registry of the blocking feature.
fn blocking_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(BlockingQueueFeature)]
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

/// One row of "Pass runs the autopilot step".
struct Row {
    /// The row's name.
    name: &'static str,
    /// The row's `osq.toml`, or none.
    toml: Option<&'static str>,
    /// Whether the row starts a queue call.
    starts: bool,
}

/// Every row of "Pass runs the autopilot step".
const ROWS: &[Row] = &[
    Row {
        name: "on",
        toml: Some(ON),
        starts: true,
    },
    Row {
        name: "none",
        toml: None,
        starts: false,
    },
    Row {
        name: "no-planner",
        toml: Some(
            "[autopilot]\nenabled = true\n[vcs]\nenabled = true\nauthor = \"Test <test@example.com>\"\n",
        ),
        starts: false,
    },
    Row {
        name: "vcs-off",
        toml: Some("[autopilot]\nenabled = true\n[planner]\nharness = \"pi\"\nmodel = \"m\"\n"),
        starts: false,
    },
    Row {
        name: "stop",
        toml: Some(ON),
        starts: false,
    },
    Row {
        name: "paused",
        toml: Some(ON),
        starts: false,
    },
];

/// Writes one row's repository and files.
fn build_row(row: &Row) -> PathBuf {
    let root = scratch("pass_autopilot", row.name);
    match row.toml {
        Some(toml) => repository(&root, &[("osq.toml", toml)]),
        None => repository(&root, &[]),
    };
    match row.name {
        "stop" => write_file(
            &root,
            "openspec/.run/autopilot-stop.md",
            "---\nreason: halted\nitem: x\ncommand: osq retry 001 1\nat: 2026-11-04T10:00:00.000Z\n---\n",
        ),
        "paused" => {
            let change = change_with_tasks(&root, "001-a", 1);
            approved(&change);
            pause(&change, "1", "2026-11-04T11:00:00.000Z");
        }
        _ => {}
    }
    root
}

/// Proves every row of "Pass runs the autopilot step".
///
/// Covers: rust-loop/pass-runs-the-autopilot-step
#[test]
fn pass_runs_the_autopilot_step() {
    for row in ROWS {
        let root = build_row(row);
        let mut loop_ = loop_for(&root, queue_registry);

        let first = loop_.pass(now()).expect("the first pass runs");
        assert!(!first.started.iter().any(|folder| folder == "autopilot"));
        assert!(loop_.wait_lanes(Duration::from_secs(10)));
        let first_calls = calls(&root);
        if row.starts {
            assert_eq!(first_calls, ["--autopilot"], "row {}", row.name);
        } else {
            assert!(first_calls.is_empty(), "row {}", row.name);
        }

        let second = loop_.pass(now()).expect("the second pass runs");
        assert!(!second.started.iter().any(|folder| folder == "autopilot"));
        assert!(
            second.lanes.iter().all(|lane| lane.folder != "autopilot"),
            "row {}",
            row.name
        );
        assert!(loop_.wait_lanes(Duration::from_secs(10)));
    }
}

/// Proves a failed or panicking autopilot lane is reported and logs no event.
///
/// Covers: rust-loop/autopilot-lane-that-fails
#[test]
fn autopilot_lane_that_fails() {
    let rows: [(&str, Registry, &str); 2] = [
        ("failed", failing_registry, "queue failed: no"),
        ("panicked", panic_registry, "boom"),
    ];
    for (row, registry, expected) in rows {
        let root = scratch("pass_autopilot", row);
        repository(&root, &[("osq.toml", ON)]);
        let change = change_with_tasks(&root, "001-a", 1);
        let mut loop_ = loop_for(&root, registry);

        let first = loop_.pass(now()).expect("the first pass runs");
        assert!(!first.started.iter().any(|folder| folder == "autopilot"));
        assert!(loop_.wait_lanes(Duration::from_secs(10)));
        let second = loop_.pass(now()).expect("the second pass runs");

        match outcome_for(&second, "autopilot") {
            LaneOutcome::Failed(message) => {
                if row == "failed" {
                    assert_eq!(message, expected);
                } else {
                    assert!(message.contains(expected), "{message}");
                }
            }
            LaneOutcome::Finished => panic!("{row} did not fail"),
        }
        assert!(!read_change_events(&change).contains("lane_failed"));
        assert!(loop_.wait_lanes(Duration::from_secs(10)));
    }
}

/// Proves a live autopilot lane is not started a second time.
///
/// Covers: rust-loop/a-live-autopilot-lane-is-not-started-twice
#[test]
fn a_live_autopilot_lane_is_not_started_twice() {
    let root = scratch("pass_autopilot", "live");
    repository(&root, &[("osq.toml", ON)]);
    let mut loop_ = loop_for(&root, blocking_registry);

    let first = loop_.pass(now()).expect("the first pass runs");
    assert!(!first.started.iter().any(|folder| folder == "autopilot"));
    wait_until_calls(&root, 1);
    let second = loop_.pass(now()).expect("the second pass runs");
    assert!(!second.started.iter().any(|folder| folder == "autopilot"));
    assert_eq!(calls(&root).len(), 1);

    write_file(&root, RELEASE, "");
    assert!(loop_.wait_lanes(Duration::from_secs(10)));
}
