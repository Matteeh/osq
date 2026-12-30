//! Proves the log lines of one loop pass and the supervisor's restart rule.

use std::path::PathBuf;
use std::time::Duration;

use osq_core::event::DeadReason;
use osq_feature_watch::{LoopExit, Restart, next_restart, pass_lines};
use osq_kernel_config::WatchConfig;
use osq_kernel_loop::{
    Conflict, Holds, LaneError, LaneOutcome, LaneReport, PassReport, PassStep, ReactionFailure,
    ReapedLock, StoppedGroup, WorktreeOutcome, WorktreeRebuild,
};

/// An empty set of holds, so a report can name its other fields.
fn no_holds() -> Holds {
    Holds {
        pause: None,
        autopilot_stop: None,
    }
}

/// A report whose only set fields are its four steps, a poll and one busy
/// folder.
fn quiet_report() -> PassReport {
    PassReport {
        steps: vec![
            PassStep::Housekeeping,
            PassStep::Holds,
            PassStep::Schedule,
            PassStep::Deliver,
        ],
        holds: no_holds(),
        conflicts: Vec::new(),
        started: Vec::new(),
        busy: vec!["006-f".to_owned()],
        lanes: Vec::new(),
        reaped: Vec::new(),
        stopped: Vec::new(),
        worktrees: Vec::new(),
        failures: Vec::new(),
        warnings: Vec::new(),
        poll: Duration::from_secs(1),
        deadline_ms: None,
        runs: Vec::new(),
    }
}

/// Proves a pass's lines come in the order "Pass lines" names.
///
/// Covers: rust-watch/lines-of-a-pass
#[test]
fn lines_of_a_pass() {
    let report = PassReport {
        lanes: vec![
            LaneReport {
                folder: "001-a".to_owned(),
                errors: vec![LaneError {
                    task: "1".to_owned(),
                    message: "run failed: no".to_owned(),
                }],
                outcome: LaneOutcome::Finished,
            },
            LaneReport {
                folder: "002-b".to_owned(),
                errors: Vec::new(),
                outcome: LaneOutcome::Failed("boom".to_owned()),
            },
        ],
        reaped: vec![ReapedLock {
            folder: "003-c".to_owned(),
            task: "2".to_owned(),
            reason: DeadReason::Crashed,
            pid: 7,
            started_at: 0,
        }],
        stopped: vec![StoppedGroup {
            folder: "003-c".to_owned(),
            task: "1".to_owned(),
            pid: 4242,
            pgid: 4242,
        }],
        worktrees: vec![WorktreeRebuild {
            folder: "007-g".to_owned(),
            path: PathBuf::from("/w/007-g"),
            outcome: WorktreeOutcome::Rebuilt,
        }],
        started: vec!["004-d".to_owned(), "005-e".to_owned()],
        failures: vec![ReactionFailure {
            feature: "run".to_owned(),
            event: "lock_reaped".to_owned(),
            change: "003-c".to_owned(),
            message: "no".to_owned(),
        }],
        warnings: vec!["w".to_owned()],
        conflicts: vec![Conflict {
            folder: "006-f".to_owned(),
            against: "main".to_owned(),
            paths: vec!["a".to_owned()],
        }],
        ..quiet_report()
    };
    assert_eq!(
        pass_lines(&report),
        vec![
            "001-a task 1: run failed: no".to_owned(),
            "lane finished: 001-a".to_owned(),
            "lane failed: 002-b: boom".to_owned(),
            "reaped lock: 003-c task 2 (crashed)".to_owned(),
            "stopped stray group 4242: 003-c task 1".to_owned(),
            "recreated worktree /w/007-g for 007-g".to_owned(),
            "started: 004-d".to_owned(),
            "started: 005-e".to_owned(),
            "run could not handle lock_reaped for 003-c: no".to_owned(),
            "w".to_owned(),
        ]
    );
}

/// Proves a pass in which nothing happened gives no line.
///
/// Covers: rust-watch/lines-of-an-empty-pass
#[test]
fn lines_of_an_empty_pass() {
    assert_eq!(pass_lines(&quiet_report()), Vec::<String>::new());
}

/// Asserts one restart table row's wait, next delay and line.
fn assert_restart(
    watch: &WatchConfig,
    exit: &LoopExit,
    ran: u64,
    delay: u64,
    wait: u64,
    next: u64,
    line: &str,
) {
    assert_eq!(
        next_restart(
            exit,
            Duration::from_secs(ran),
            Duration::from_secs(delay),
            watch
        ),
        Restart {
            wait: Duration::from_secs(wait),
            next_delay: Duration::from_secs(next),
            line: line.to_owned(),
        },
        "{exit:?} after {ran}s with delay {delay}s"
    );
}

/// Proves every restart table row's wait, next delay and line.
///
/// Covers: rust-watch/restart-table
#[test]
fn restart_table() {
    let watch = WatchConfig::default();
    assert_restart(
        &watch,
        &LoopExit::Code(75),
        1,
        40,
        0,
        5,
        "new osq build; restarting the loop",
    );
    assert_restart(
        &watch,
        &LoopExit::Code(1),
        1,
        5,
        5,
        10,
        "loop exited with 1; restarting in 5s",
    );
    assert_restart(
        &watch,
        &LoopExit::Code(1),
        1,
        160,
        160,
        300,
        "loop exited with 1; restarting in 160s",
    );
    assert_restart(
        &watch,
        &LoopExit::Code(1),
        1,
        300,
        300,
        300,
        "loop exited with 1; restarting in 300s",
    );
    assert_restart(
        &watch,
        &LoopExit::Code(0),
        301,
        160,
        5,
        10,
        "loop exited with 0; restarting in 5s",
    );
    assert_restart(
        &watch,
        &LoopExit::Code(1),
        300,
        160,
        160,
        300,
        "loop exited with 1; restarting in 160s",
    );
    assert_restart(
        &watch,
        &LoopExit::Signal(9),
        1,
        5,
        5,
        10,
        "loop exited with signal 9; restarting in 5s",
    );
    assert_restart(
        &watch,
        &LoopExit::NotStarted("no such file".to_owned()),
        0,
        5,
        5,
        10,
        "loop could not start: no such file; restarting in 5s",
    );
}
