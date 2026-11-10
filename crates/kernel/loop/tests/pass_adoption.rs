//! Proves a pass starts a lane for a lock left for adoption, and leaves a
//! change whose lock was reaped busy.

mod pass_support;

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use osq_core::event::DeadReason;
use osq_core::{Command as FeatureCommand, Feature, FeatureError, Invocation, Output};
use osq_kernel_loop::{LaneMode, Loop, LoopSetup, ReapedLock};
use osq_kernel_storage::timestamp_ms;
use pass_support::{approved, change_with_tasks, done, scratch, write_file};

/// The fixed time every test's pass runs at.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// The file the run feature records its arguments to.
const RUNS: &str = ".run/pass-adoption-runs";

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

/// Appends one `run` invocation's id and task to the root's record.
fn record(root: &Path, id: &str, task: &str) {
    let path = root.join(RUNS);
    fs::create_dir_all(path.parent().expect("the record has a folder"))
        .expect("the record folder is created");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the run record is opened");
    writeln!(file, "{id} {task}").expect("the run is recorded");
}

/// The `run` invocations the root's record holds, in order.
fn runs(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join(RUNS))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// A `run` feature that records each invocation and marks its task done.
struct RunFeature;

impl Feature for RunFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "run"
    }

    /// The `run` command.
    fn commands(&self) -> Vec<FeatureCommand> {
        vec![FeatureCommand::new("run", "runs a task", "")]
    }

    /// Records the invocation and marks its task done.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().map_or("", String::as_str);
        let task = invocation.args.get(1).map_or("", String::as_str);
        record(&invocation.root, id, task);
        done(&change_folder(&invocation.root, id), task);
        Ok(Output::text(""))
    }
}

/// The registry of the feature that runs tasks.
fn run_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(RunFeature)]
}

/// A loop over one root with one-task lanes.
fn loop_for(root: &Path) -> Loop {
    Loop::new(LoopSetup {
        root: root.to_path_buf(),
        registry: run_registry,
        lane_mode: LaneMode::OneTask,
    })
}

/// Writes a change's running lock for task 1, held by a pid that has exited.
fn exited_lock(change: &Path, started_at: i64) -> u32 {
    let mut exited = Command::new("/bin/sh")
        .arg("-c")
        .arg("exit 0")
        .spawn()
        .expect("the program starts");
    let pid = exited.id();
    exited.wait().expect("the program ends");
    write_file(
        change,
        ".run/running/1.pid",
        &format!("{{\"pid\":{pid},\"startedAt\":{started_at}}}\n"),
    );
    pid
}

/// Proves that an adoptable lock starts a lane for its task, and a lock that
/// was reaped leaves the change busy.
///
/// Covers: rust-loop/pass-starts-a-lane-for-an-adoptable-lock
#[test]
fn pass_starts_a_lane_for_an_adoptable_lock() {
    for row in ["adoptable", "missing"] {
        let root = scratch("pass_adoption", row);
        let change = change_with_tasks(&root, "001-a", 1);
        approved(&change);
        let adoptable = row == "adoptable";
        if adoptable {
            write_file(&change, ".run/output/1.jsonl", "");
        }
        let started_at = now() - 60_000;
        let pid = exited_lock(&change, started_at);
        let mut loop_ = loop_for(&root);

        let report = loop_.pass(now()).expect("the pass runs");
        assert!(
            loop_.wait_lanes(Duration::from_secs(10)),
            "{row}: every lane reports"
        );

        if adoptable {
            assert_eq!(report.reaped, Vec::new(), "{row}");
            assert_eq!(report.started, ["001-a"], "{row}");
            assert_eq!(report.busy, Vec::<String>::new(), "{row}");
            assert_eq!(runs(&root), ["001 1"], "{row}");
            assert!(change.join(".run/done/1").is_file(), "{row}");
        } else {
            assert_eq!(
                report.reaped,
                vec![ReapedLock {
                    folder: "001-a".to_owned(),
                    task: "1".to_owned(),
                    reason: DeadReason::Crashed,
                    pid,
                    started_at,
                }],
                "{row}"
            );
            assert_eq!(report.started, Vec::<String>::new(), "{row}");
            assert_eq!(report.busy, ["001-a"], "{row}");
            assert!(runs(&root).is_empty(), "{row}");
        }
    }
}
