//! Proves a failed adoption waits one poll, and a successful lane clears that
//! wait.

mod pass_support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use osq_core::{Command as FeatureCommand, Feature, FeatureError, Invocation, Output};
use osq_kernel_loop::{LaneError, LaneMode, LaneOutcome, Loop, LoopSetup};
use osq_kernel_storage::{append_line, timestamp_ms};
use pass_support::{approved, change_with_tasks, done, read_change_events, scratch, write_file};

/// The fixed time every test's passes count from.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// The file the run feature records its arguments to.
const RUNS: &str = ".run/adoption-wait-runs";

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
    append_line(&path, &format!("{id} {task}")).expect("the run is recorded");
}

/// The `run` invocations the root's record holds, in order.
fn runs(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join(RUNS))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// A `run` feature that fails while `.run/slow` exists and marks its task done
/// otherwise.
struct SlowFeature;

impl Feature for SlowFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "run"
    }

    /// The `run` command.
    fn commands(&self) -> Vec<FeatureCommand> {
        vec![FeatureCommand::new("run", "runs a task", "")]
    }

    /// Records the invocation, then fails while the slow marker exists or
    /// marks the task done.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().map_or("", String::as_str);
        let task = invocation.args.get(1).map_or("", String::as_str);
        record(&invocation.root, id, task);
        if invocation.root.join(".run/slow").exists() {
            return Err(FeatureError::failed("run", "git is slow"));
        }
        let change = change_folder(&invocation.root, id);
        done(&change, task);
        let _ = fs::remove_file(
            change
                .join(".run")
                .join("running")
                .join(format!("{task}.pid")),
        );
        Ok(Output::text(""))
    }
}

/// The registry of the feature that runs tasks.
fn run_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(SlowFeature)]
}

/// A loop over one root with one-task lanes.
fn loop_for(root: &Path) -> Loop {
    Loop::new(LoopSetup {
        root: root.to_path_buf(),
        registry: run_registry,
        lane_mode: LaneMode::OneTask,
    })
}

/// Writes a change's running lock for one task, held by a pid that has exited.
fn exited_lock(change: &Path, task: &str, started_at: i64) {
    let mut exited = Command::new("/bin/sh")
        .arg("-c")
        .arg("exit 0")
        .spawn()
        .expect("the program starts");
    let pid = exited.id();
    exited.wait().expect("the program ends");
    write_file(
        change,
        &format!(".run/running/{task}.pid"),
        &format!("{{\"pid\":{pid},\"startedAt\":{started_at}}}\n"),
    );
}

/// Runs one pass and waits for its lanes to report.
fn pass_and_wait(loop_: &mut Loop, now_ms: i64) -> osq_kernel_loop::PassReport {
    let report = loop_.pass(now_ms).expect("the pass runs");
    assert!(
        loop_.wait_lanes(Duration::from_secs(10)),
        "every lane reports"
    );
    report
}

/// Proves that an error from an adoptable lane waits one poll before the change
/// is adopted again.
///
/// Covers: rust-loop/failed-adoption-waits-one-poll
#[test]
fn failed_adoption_waits_one_poll() {
    let root = scratch("pass_adoption_wait", "failed-adoption");
    write_file(&root, "osq.toml", "[watch]\npollSeconds = 20\n");
    write_file(&root, ".run/slow", "");
    let change = change_with_tasks(&root, "001-a", 1);
    approved(&change);
    write_file(&change, ".run/output/1.jsonl", "");
    let base = now();
    exited_lock(&change, "1", base - 60_000);
    let mut loop_ = loop_for(&root);

    let first = pass_and_wait(&mut loop_, base);
    assert_eq!(first.started, ["001-a"]);

    let second = pass_and_wait(&mut loop_, base + 1_000);
    assert_eq!(second.lanes.len(), 1);
    let lane = &second.lanes[0];
    assert_eq!(lane.folder, "001-a");
    assert_eq!(lane.outcome, LaneOutcome::Finished);
    assert_eq!(
        lane.errors,
        vec![LaneError {
            task: "1".to_owned(),
            message: "run failed: git is slow".to_owned(),
        }]
    );
    assert_eq!(second.started, Vec::<String>::new());
    assert_eq!(second.busy, ["001-a"]);
    assert!(!read_change_events(&change).contains("lane_failed"));

    let third = pass_and_wait(&mut loop_, base + 20_999);
    assert_eq!(third.started, Vec::<String>::new());
    assert_eq!(third.busy, ["001-a"]);
    fs::remove_file(root.join(".run/slow")).expect("the slow marker is removed");

    let fourth = pass_and_wait(&mut loop_, base + 21_000);
    assert_eq!(fourth.started, ["001-a"]);
    assert_eq!(fourth.busy, Vec::<String>::new());

    let fifth = pass_and_wait(&mut loop_, base + 22_000);
    assert_eq!(fifth.lanes.len(), 1);
    assert_eq!(fifth.lanes[0].outcome, LaneOutcome::Finished);
    assert_eq!(fifth.lanes[0].errors, Vec::<LaneError>::new());
    assert_eq!(runs(&root), ["001 1", "001 1"]);
}

/// Proves that a lane report with no error clears an earlier adoption wait.
///
/// Covers: rust-loop/failed-adoption-waits-one-poll
#[test]
fn successful_lane_clears_adoption_wait() {
    let root = scratch("pass_adoption_wait", "clear-wait");
    write_file(&root, "osq.toml", "[watch]\npollSeconds = 20\n");
    write_file(&root, ".run/slow", "");
    let change = change_with_tasks(&root, "001-a", 2);
    approved(&change);
    let base = now();
    let mut loop_ = loop_for(&root);

    let first = pass_and_wait(&mut loop_, base);
    assert_eq!(first.started, ["001-a"]);
    fs::remove_file(root.join(".run/slow")).expect("the slow marker is removed");

    let second = pass_and_wait(&mut loop_, base + 1_000);
    assert_eq!(second.lanes.len(), 1);
    assert_ne!(second.lanes[0].errors, Vec::<LaneError>::new());
    assert_eq!(second.started, ["001-a"]);

    write_file(&change, ".run/output/2.jsonl", "");
    exited_lock(&change, "2", base - 59_000);
    let third = pass_and_wait(&mut loop_, base + 2_000);
    assert_eq!(third.lanes.len(), 1);
    assert_eq!(third.lanes[0].errors, Vec::<LaneError>::new());
    assert_eq!(third.started, ["001-a"]);
}
