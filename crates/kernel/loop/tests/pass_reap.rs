//! Proves a pass reaps stale locks and stray groups, leaves a live lock
//! busy, and carries the reaping results into its report.

mod pass_support;

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::Duration;

use osq_core::event::{DeadReason, Envelope, Event, EventKind, LockReapedData};
use osq_core::{
    Command as FeatureCommand, Feature, FeatureError, Invocation, Output, Reaction,
    parse_event_line,
};
use osq_kernel_loop::{Loop, LoopSetup, PassReport, ReapedLock, StoppedGroup};
use osq_kernel_storage::timestamp_ms;
use pass_support::{approved, change_with_tasks, pause, scratch, write_file};

/// The fixed time every pass runs at.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// The program a live lock belongs to.
const RUNNING: &str = "i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done";

/// Starts the live-lock program.
fn start_running(folder: &Path) -> Child {
    Command::new("/bin/sh")
        .arg("-c")
        .arg(RUNNING)
        .current_dir(folder)
        .spawn()
        .expect("the program starts")
}

/// Stops a child a test started and waits until it has ended.
fn stop(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// A feature that records each `lock_reaped` reaction under the root.
struct ReapFeature;

impl Feature for ReapFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "record"
    }

    /// A feature with no commands.
    fn commands(&self) -> Vec<FeatureCommand> {
        Vec::new()
    }

    /// Never runs a command.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }

    /// Reacts to `lock_reaped` events.
    fn reacts_to(&self) -> Vec<EventKind> {
        vec![EventKind::LockReaped]
    }

    /// Records the change folder a reaction belongs to.
    fn react(&self, reaction: &Reaction<'_>) -> Result<Output, FeatureError> {
        let folder = reaction
            .change
            .file_name()
            .expect("the change folder has a name")
            .to_string_lossy();
        let path = reaction.root.join(".run").join("reap-reactions");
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

/// The registry of the feature that records reaping reactions.
fn reap_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(ReapFeature)]
}

/// A registry with no features.
fn no_features() -> Vec<Box<dyn Feature>> {
    Vec::new()
}

/// A loop over one root with a registry and one-task lanes.
fn loop_for(root: &Path, registry: osq_kernel_loop::Registry) -> Loop {
    Loop::new(LoopSetup {
        root: root.to_path_buf(),
        registry,
        lane_mode: osq_kernel_loop::LaneMode::OneTask,
    })
}

/// Writes a change's running lock for task 1.
fn write_lock(change: &Path, pid: u32, started_at: i64) {
    write_file(
        change,
        ".run/running/1.pid",
        &format!("{{\"pid\":{pid},\"startedAt\":{started_at}}}\n"),
    );
}

/// Creates an approved change whose task 1 holds one scope path.
fn scoped_change(root: &Path, folder: &str, scope: &str) -> PathBuf {
    let change = change_with_tasks(root, folder, 1);
    approved(&change);
    write_file(
        &change,
        "tasks/1.md",
        &format!("---\ntitle: \"Task 1\"\nscope:\n  - {scope}\n---\n"),
    );
    change
}

/// Writes the root's stale limit in seconds.
fn stale_config(root: &Path, seconds: u64) {
    write_file(
        root,
        "osq.toml",
        &format!("[timeouts]\nstaleLockSeconds = {seconds}\n"),
    );
}

/// Proves a pass starts only the changes the scheduler selected.
///
/// Covers: rust-loop/pass-steps
#[test]
fn pass_starts_only_selected_changes() {
    let root = scratch("pass_reap", "unselected");
    scoped_change(&root, "001-a", "src/a.ts");
    scoped_change(&root, "002-b", "src/a.ts");
    let mut loop_ = loop_for(&root, no_features);

    let report = loop_.pass(now()).expect("the pass runs");

    assert_eq!(report.started, ["001-a"]);
    assert_eq!(report.busy, Vec::<String>::new());
    assert!(loop_.wait_lanes(Duration::from_secs(10)), "the lane ends");
}

/// Reads a task's `lock_reaped` line count.
fn lock_reaped_lines(change: &Path) -> usize {
    fs::read_to_string(change.join(".run").join("events").join("1.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter(|line| {
            matches!(
                parse_event_line(line),
                Ok(Envelope {
                    event: Event::LockReaped(_),
                    ..
                })
            )
        })
        .count()
}

/// Proves a pass reaps an exited lock, leaves the change busy, records the
/// event and delivers it in the same pass.
///
/// Covers: rust-loop/pass-reaps-a-crashed-lock
#[test]
fn pass_reaps_a_crashed_lock() {
    let root = scratch("pass_reap", "crashed");
    let change = change_with_tasks(&root, "001-a", 1);
    approved(&change);
    let mut exited = Command::new("/bin/sh")
        .arg("-c")
        .arg("exit 0")
        .spawn()
        .expect("the program starts");
    let pid = exited.id();
    exited.wait().expect("the program ends");
    let started_at = now() - 60_000;
    write_lock(&change, pid, started_at);
    let mut loop_ = loop_for(&root, reap_registry);

    let report = loop_.pass(now()).expect("the pass runs");

    assert_eq!(
        report.reaped,
        vec![ReapedLock {
            folder: "001-a".to_owned(),
            task: "1".to_owned(),
            reason: DeadReason::Crashed,
            pid,
            started_at,
        }]
    );
    assert_eq!(report.started, Vec::<String>::new());
    assert_eq!(report.busy, ["001-a"]);
    assert_eq!(lock_reaped_lines(&change), 1);
    let reactions = fs::read_to_string(root.join(".run").join("reap-reactions"))
        .expect("the reaction record is read");
    assert_eq!(reactions, "001-a\n");
}

/// Proves a pass keeps a live lock, leaves the change busy and gives the
/// lock's stale deadline.
///
/// Covers: rust-loop/pass-keeps-a-live-lock
#[test]
fn pass_keeps_a_live_lock() {
    let root = scratch("pass_reap", "live");
    stale_config(&root, 60);
    let change = change_with_tasks(&root, "001-a", 1);
    approved(&change);
    let child = start_running(&change);
    write_lock(&change, child.id(), now());
    let mut loop_ = loop_for(&root, no_features);

    let report = loop_.pass(now()).expect("the pass runs");

    assert_eq!(report.reaped, Vec::new());
    assert_eq!(report.stopped, Vec::new());
    assert_eq!(report.started, Vec::<String>::new());
    assert_eq!(report.busy, ["001-a"]);
    assert_eq!(report.deadline_ms, Some(now() + 60_000));
    stop(child);
}

/// Proves a pass gives the earlier of a pause's end and a kept lock's
/// deadline.
///
/// Covers: rust-loop/wake-inputs-of-a-pass
#[test]
fn pass_gives_the_earlier_deadline() {
    let rows = [
        ("reap-earlier", "2026-11-04T11:00:00.000Z", now() + 60_000),
        (
            "pause-earlier",
            "2026-11-04T10:00:30.000Z",
            timestamp_ms("2026-11-04T10:00:30.000Z").expect("the pause is fixed-form"),
        ),
    ];
    for (row, until, expected) in rows {
        let root = scratch("pass_reap", row);
        stale_config(&root, 60);
        let change = change_with_tasks(&root, "001-a", 1);
        approved(&change);
        let paused = change_with_tasks(&root, "002-b", 1);
        approved(&paused);
        pause(&paused, "1", until);
        let child = start_running(&change);
        write_lock(&change, child.id(), now());
        let mut loop_ = loop_for(&root, no_features);

        let report = loop_.pass(now()).expect("the pass runs");

        assert_eq!(report.deadline_ms, Some(expected), "{row}");
        stop(child);
    }
}

/// Proves a pass joins a stopped stray group into its report.
///
/// Covers: rust-loop/stray-groups-by-lock
#[test]
fn pass_reports_a_stopped_group() {
    let root = scratch("pass_reap", "stray");
    let change = change_with_tasks(&root, "001-a", 1);
    let mut child = Command::new("/bin/sh")
        .arg("-c")
        .arg(RUNNING)
        .current_dir(&change)
        .process_group(0)
        .spawn()
        .expect("the program starts");
    let pid = child.id();
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("the pid has a stat file");
    let ticks = stat
        .rsplit_once(')')
        .expect("a stat file has a command field")
        .1
        .split_whitespace()
        .nth(19)
        .expect("a stat file has a start field");
    write_file(
        &change,
        ".run/running/1.process.json",
        &format!("{{\"pid\":{pid},\"pgid\":{pid},\"startTicks\":{ticks}}}\n"),
    );
    let mut loop_ = loop_for(&root, no_features);

    let report: PassReport = loop_.pass(now()).expect("the pass runs");

    assert_eq!(
        report.stopped,
        vec![StoppedGroup {
            folder: "001-a".to_owned(),
            task: "1".to_owned(),
            pid,
            pgid: pid,
        }]
    );
    let started = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                assert!(
                    started.elapsed() < Duration::from_secs(1),
                    "pid {pid} is still alive"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("cannot wait for pid {pid}: {error}"),
        }
    }
}

/// Proves the reaped event a pass writes carries the pass's timestamp.
///
/// Covers: rust-loop/pass-reaps-a-crashed-lock
#[test]
fn pass_reaped_event_has_the_pass_time() {
    let root = scratch("pass_reap", "timestamp");
    let change = change_with_tasks(&root, "001-a", 1);
    approved(&change);
    let mut exited = Command::new("/bin/sh")
        .arg("-c")
        .arg("exit 0")
        .spawn()
        .expect("the program starts");
    let pid = exited.id();
    exited.wait().expect("the program ends");
    write_lock(&change, pid, now() - 60_000);
    let mut loop_ = loop_for(&root, no_features);

    loop_.pass(now()).expect("the pass runs");

    let line = fs::read_to_string(change.join(".run").join("events").join("1.jsonl"))
        .expect("the task's event file reads");
    let parsed = parse_event_line(line.lines().next().expect("one event line"))
        .expect("the event line reads");
    assert_eq!(parsed.timestamp, "2026-11-04T10:00:00.000Z");
    assert!(matches!(
        parsed.event,
        Event::LockReaped(LockReapedData { .. })
    ));
}
