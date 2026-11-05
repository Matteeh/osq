//! Proves the loop's wake inputs, its sleep length and its run loop.

mod pass_support;

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use osq_core::Feature;
use osq_kernel_loop::{Clock, LaneMode, Loop, LoopSetup, PassReport, Wake, wake_after};
use osq_kernel_storage::timestamp_ms;
use pass_support::{approved, change_with_tasks, done, pause, scratch, write_file};

/// The fixed time the tests run a pass at.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// The fixed deadline the tests read.
fn deadline() -> i64 {
    timestamp_ms("2026-11-04T11:00:00.000Z").expect("the deadline is fixed-form")
}

/// A registry with no features, so a lane only records its report.
fn no_features() -> Vec<Box<dyn Feature>> {
    Vec::new()
}

/// A clock frozen at the fixed test time.
struct FixedClock;

impl Clock for FixedClock {
    /// The fixed test time.
    fn now_ms(&self) -> i64 {
        now()
    }
}

/// Writes the row's `[watch]` table below its root.
fn watch_config(root: &std::path::Path, seconds: u64) {
    write_file(
        root,
        "osq.toml",
        &format!("[watch]\npollSeconds = {seconds}\n"),
    );
}

/// Proves every row of "Wake inputs of a pass".
///
/// Covers: rust-loop/wake-inputs-of-a-pass
#[test]
fn wake_inputs_of_a_pass() {
    let rows = ["ready", "paused", "running"];
    for row in rows {
        let root = scratch("loop_wake", &format!("inputs-{row}"));
        watch_config(&root, 7);
        let change = change_with_tasks(&root, "001-a", if row == "running" { 2 } else { 1 });
        approved(&change);
        if row == "running" {
            done(&change, "1");
        }
        let mut expected_runs: Vec<PathBuf> = Vec::new();
        let mut expected_deadline = None;
        match row {
            "paused" => {
                let other = change_with_tasks(&root, "002-b", 1);
                approved(&other);
                pause(&other, "1", "2026-11-04T11:00:00.000Z");
                expected_deadline = Some(deadline());
            }
            _ => expected_runs.push(change.join(".run")),
        }
        let mut loop_ = Loop::new(LoopSetup {
            root,
            registry: no_features,
            lane_mode: LaneMode::OneTask,
        });

        let report = loop_.pass(now()).expect("the pass runs");

        assert_eq!(report.poll, Duration::from_secs(7), "{row}");
        assert_eq!(report.deadline_ms, expected_deadline, "{row}");
        assert_eq!(report.runs, expected_runs, "{row}");
    }
}

/// Proves every row of "Sleep length".
///
/// Covers: rust-loop/sleep-length
#[test]
fn sleep_length() {
    let poll = Duration::from_secs(30);
    let rows = [
        (1000, None, Duration::from_secs(30)),
        (1000, Some(6000), Duration::from_secs(5)),
        (1000, Some(1000), Duration::ZERO),
        (1000, Some(500), Duration::ZERO),
        (1000, Some(61_000), Duration::from_secs(30)),
    ];
    for (at, deadline_ms, expected) in rows {
        assert_eq!(
            wake_after(at, poll, deadline_ms),
            expected,
            "now {at} with deadline {deadline_ms:?}"
        );
    }
}

/// Runs one loop in a thread and gives its outcome and `until` calls, failing
/// instead of hanging when the loop sleeps to the poll.
fn run_bounded(
    root: &std::path::Path,
    index: usize,
    expected_calls: usize,
) -> (Result<(), String>, usize) {
    let root = root.to_path_buf();
    let (sender, receiver) = mpsc::channel();
    let thread = std::thread::spawn(move || {
        let mut loop_ = Loop::new(LoopSetup {
            root,
            registry: no_features,
            lane_mode: LaneMode::OneTask,
        });
        let mut wake = Wake::new();
        let signals = wake.sender();
        let mut calls = 0;
        let mut until = |_report: &PassReport| {
            calls += 1;
            match index {
                0 => true,
                1 => {
                    if calls == 1 {
                        for _ in 0..3 {
                            signals.wake();
                        }
                    }
                    calls == 2
                }
                2 => {
                    if calls <= 2 {
                        signals.wake();
                    }
                    calls == 3
                }
                _ => calls == 2,
            }
        };
        let outcome = loop_.run(&mut wake, &FixedClock, &mut until);
        let _ = sender.send((outcome.map_err(|error| error.to_string()), calls));
    });
    let outcome_calls = receiver
        .recv_timeout(Duration::from_secs(5))
        .unwrap_or_else(|error| panic!("the run stops before the poll: {error}"));
    thread.join().expect("the run thread ends");
    assert_eq!(outcome_calls.1, expected_calls, "until calls");
    outcome_calls
}

/// Proves every row of "Run until".
///
/// Covers: rust-loop/run-until
#[test]
fn run_until() {
    let rows = [
        ("first", 1_usize),
        ("signals-once", 2),
        ("signals-twice", 3),
    ];
    for (index, (label, expected_calls)) in rows.into_iter().enumerate() {
        let root = scratch("loop_wake", &format!("until-{label}"));
        watch_config(&root, 30);
        let started = Instant::now();
        let (outcome, _calls) = run_bounded(&root, index, expected_calls);
        assert!(outcome.is_ok(), "{label}: {:?}", outcome.err());
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{label} returns well before the poll"
        );
    }
}

/// Proves a run sleeps to a pause's deadline before its next pass.
///
/// Covers: rust-loop/run-sleeps-to-the-deadline
#[test]
fn run_sleeps_to_the_deadline() {
    let root = scratch("loop_wake", "deadline");
    watch_config(&root, 30);
    let change = change_with_tasks(&root, "002-b", 1);
    approved(&change);
    pause(&change, "1", "2026-11-04T10:00:00.200Z");

    let started = Instant::now();
    let (outcome, _calls) = run_bounded(&root, 3, 2);
    let elapsed = started.elapsed();

    assert!(outcome.is_ok(), "{:?}", outcome.err());
    assert!(
        elapsed >= Duration::from_millis(150),
        "the run sleeps to the deadline, not less: {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "the run wakes at the deadline, not the poll: {elapsed:?}"
    );
}

/// Proves the system clock reads a plausible epoch time.
///
/// Covers: rust-loop/run-until
#[test]
fn system_clock_reads_the_time() {
    use osq_kernel_loop::SystemClock;

    let at = SystemClock.now_ms();
    let start = timestamp_ms("2001-01-01T00:00:00.000Z").expect("the start is fixed-form");
    assert!(at > start, "{at} is a real epoch time");
}
