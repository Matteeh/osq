//! Proves the loop reaps a stale running lock once, leaves it in place, and
//! records each reaped lock as a `lock_reaped` event.

mod pass_support;

use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use osq_core::event::{DeadReason, Envelope, Event, LockReapedData, event_line};
use osq_kernel_loop::{ChangeReap, PassError, ReapCheck, ReapedLock, StoppedGroup, reap_change};
use pass_support::{active_change, scratch, write_file};

/// The pass time every check uses.
const NOW: i64 = 1_793_872_800_000;

/// The stale limit in milliseconds.
const STALE_MS: i64 = 2_700_000;

/// The text a test writes into a change's `1.pid` lock.
enum LockText {
    /// The object rust-run writes.
    Json {
        /// The lock's pid.
        pid: u32,
        /// When the run started.
        started_at: i64,
    },
    /// Text that is not the object rust-run writes.
    Invalid {
        /// The lock file's modified time.
        modified_ms: i64,
    },
}

/// A scratch change with a fake proc root holding only pid 4242.
fn setup(test: &str, row: &str) -> (PathBuf, PathBuf) {
    let root = scratch(test, row);
    let change = active_change(&root, "001-a");
    let proc_root = root.join("proc");
    fs::create_dir_all(proc_root.join("4242")).expect("the fake proc folder is created");
    (change, proc_root)
}

/// Writes a change's `1.pid` and, when given, sets its modified time.
fn write_lock(change: &Path, text: &str, modified_ms: Option<i64>) -> PathBuf {
    write_file(change, ".run/running/1.pid", text);
    let path = change.join(".run").join("running").join("1.pid");
    if let Some(ms) = modified_ms {
        let stamp = UNIX_EPOCH
            + Duration::from_millis(
                u64::try_from(ms).expect("the modified time is after the epoch"),
            );
        OpenOptions::new()
            .write(true)
            .open(&path)
            .expect("the lock opens for its modified time")
            .set_modified(stamp)
            .expect("the lock's modified time is set");
    }
    path
}

/// The check every call uses, with this process standing in for the loop.
fn check(proc_root: &Path, lane_live: bool) -> ReapCheck<'_> {
    ReapCheck {
        proc_root,
        own_pid: 4300,
        lane_live,
        stale: Duration::from_mins(45),
        grace: Duration::from_secs(2),
        now_ms: NOW,
    }
}

/// One "Locks by holder" row's lock, check and expected result.
struct Row {
    /// The row's name.
    name: &'static str,
    /// The text its lock holds.
    lock: LockText,
    /// Whether the loop has a live lane for the change.
    lane_live: bool,
    /// The lock's expected reaping, when it is reaped.
    reaped: Option<(DeadReason, u32, i64)>,
    /// The change's expected deadline, when it keeps the lock.
    deadline: Option<i64>,
}

/// Builds one row.
fn row(
    name: &'static str,
    lock: LockText,
    lane_live: bool,
    reaped: Option<(DeadReason, u32, i64)>,
    deadline: Option<i64>,
) -> Row {
    Row {
        name,
        lock,
        lane_live,
        reaped,
        deadline,
    }
}

/// Builds the object rust-run writes into a lock.
fn json(pid: u32, started_at: i64) -> LockText {
    LockText::Json { pid, started_at }
}

/// Builds lock text that does not read.
fn invalid(modified_ms: i64) -> LockText {
    LockText::Invalid { modified_ms }
}

/// The "Locks by holder" table.
fn rows() -> Vec<Row> {
    vec![
        row(
            "live",
            json(4242, NOW - 60_000),
            false,
            None,
            Some(NOW + STALE_MS - 60_000),
        ),
        row(
            "missing-holder",
            json(4243, NOW - 60_000),
            false,
            Some((DeadReason::Crashed, 4243, NOW - 60_000)),
            None,
        ),
        row(
            "stale",
            json(4242, NOW - 2_701_000),
            false,
            Some((DeadReason::Timeout, 4242, NOW - 2_701_000)),
            None,
        ),
        row("own-live-lane", json(4300, NOW - 60_000), true, None, None),
        row(
            "own-live-lane-after-sleep",
            json(4300, NOW - 2_701_000),
            true,
            None,
            None,
        ),
        row(
            "own-dead-lane-stale",
            json(4300, NOW - 2_701_000),
            false,
            Some((DeadReason::Timeout, 4300, NOW - 2_701_000)),
            None,
        ),
        row(
            "other-holder-stale-beside-live-lane",
            json(4242, NOW - 2_701_000),
            true,
            Some((DeadReason::Timeout, 4242, NOW - 2_701_000)),
            None,
        ),
        row(
            "own-dead-lane",
            json(4300, NOW - 60_000),
            false,
            Some((DeadReason::Crashed, 4300, NOW - 60_000)),
            None,
        ),
        row(
            "unreadable-fresh",
            invalid(NOW),
            false,
            None,
            Some(NOW + STALE_MS),
        ),
        row(
            "unreadable-stale",
            invalid(NOW - 2_701_000),
            false,
            Some((DeadReason::Timeout, 0, NOW - 2_701_000)),
            None,
        ),
    ]
}

/// Proves "Locks by holder", every row: each lock is kept or reaped with the
/// row's reason and pid, and kept locks give their deadline.
///
/// Covers: rust-loop/locks-by-holder
#[test]
fn locks_by_holder() {
    for row in rows() {
        let (change, proc_root) = setup("reap_locks", row.name);
        match row.lock {
            LockText::Json { pid, started_at } => {
                write_lock(
                    &change,
                    &format!("{{\"pid\":{pid},\"startedAt\":{started_at}}}"),
                    None,
                );
            }
            LockText::Invalid { modified_ms } => {
                write_lock(&change, "not json", Some(modified_ms));
            }
        }
        let result = reap_change(&change, &check(&proc_root, row.lane_live))
            .expect("the change's locks are reaped");
        let expected: Vec<ReapedLock> = row
            .reaped
            .map(|(reason, pid, started_at)| {
                vec![ReapedLock {
                    folder: "001-a".to_owned(),
                    task: "1".to_owned(),
                    reason,
                    pid,
                    started_at,
                }]
            })
            .unwrap_or_default();
        assert_eq!(result.reaped, expected, "{}: reaped", row.name);
        assert_eq!(result.deadline_ms, row.deadline, "{}: deadline", row.name);
        assert_eq!(
            result.stopped,
            Vec::<StoppedGroup>::new(),
            "{}: stopped",
            row.name
        );
    }
}

/// Proves a lock is reaped once, its event written once, and its bytes left
/// unchanged.
///
/// Covers: rust-loop/a-lock-is-reaped-once
#[test]
fn a_lock_is_reaped_once() {
    let (change, proc_root) = setup("reap_locks", "once");
    let path = write_lock(&change, "{\"pid\":4243,\"startedAt\":1793872740000}", None);
    let before = fs::read(&path).expect("the lock reads before reaping");
    let expected = ReapedLock {
        folder: "001-a".to_owned(),
        task: "1".to_owned(),
        reason: DeadReason::Crashed,
        pid: 4243,
        started_at: 1_793_872_740_000,
    };
    for _ in 0..2 {
        let result =
            reap_change(&change, &check(&proc_root, false)).expect("the change's lock is reaped");
        assert_eq!(
            result,
            ChangeReap {
                reaped: vec![expected.clone()],
                stopped: Vec::new(),
                adoptable: Vec::new(),
                deadline_ms: None,
            }
        );
    }
    let events = fs::read_to_string(change.join(".run").join("events").join("1.jsonl"))
        .expect("the task's event file reads");
    let lines: Vec<&str> = events.lines().collect();
    assert_eq!(lines.len(), 1, "one lock_reaped line");
    let line = event_line(&Envelope {
        timestamp: "2026-11-05T10:00:00.000Z".to_owned(),
        event: Event::LockReaped(LockReapedData {
            task: "1".to_owned(),
            reason: DeadReason::Crashed,
            pid: 4243,
            started_at: 1_793_872_740_000,
        }),
    });
    assert_eq!(lines[0], line);
    assert_eq!(fs::read(&path).expect("the lock still reads"), before);
}

/// Proves a lock exactly at the stale limit is kept, not reaped.
///
/// Covers: rust-loop/locks-by-holder
#[test]
fn a_lock_at_the_stale_limit_is_kept() {
    let (change, proc_root) = setup("reap_locks", "stale-limit");
    write_lock(
        &change,
        &format!("{{\"pid\":4242,\"startedAt\":{}}}", NOW - STALE_MS),
        None,
    );
    let result =
        reap_change(&change, &check(&proc_root, false)).expect("the change's lock is checked");
    assert!(result.reaped.is_empty(), "the limit itself is not stale");
    assert_eq!(result.deadline_ms, Some(NOW));
}

/// Proves a lock or event file that cannot be read is an I/O error naming
/// the file, and a lock that vanished is skipped.
///
/// Covers: rust-loop/no-running-locks
#[test]
fn unreadable_lock_files_name_the_file() {
    let (change, proc_root) = setup("reap_locks", "running-is-a-file");
    write_file(&change, ".run/running", "not a folder");
    let error = reap_change(&change, &check(&proc_root, false))
        .expect_err("a running path that is not a folder fails");
    assert!(matches!(error, PassError::Io { file, .. } if file.ends_with(".run/running")));

    let (change, proc_root) = setup("reap_locks", "lock-is-a-folder");
    fs::create_dir_all(change.join(".run").join("running").join("1.pid"))
        .expect("the lock folder is created");
    let error = reap_change(&change, &check(&proc_root, false))
        .expect_err("a lock that is not a file fails");
    assert!(matches!(error, PassError::Io { file, .. } if file.ends_with("1.pid")));

    let (change, proc_root) = setup("reap_locks", "vanished-lock");
    let running = change.join(".run").join("running");
    fs::create_dir_all(&running).expect("the running folder is created");
    #[cfg(unix)]
    std::os::unix::fs::symlink("/nonexistent-lock-target", running.join("1.pid"))
        .expect("the dangling lock link is created");
    #[cfg(unix)]
    {
        let result = reap_change(&change, &check(&proc_root, false))
            .expect("a lock that vanished is skipped");
        assert_eq!(
            result,
            ChangeReap {
                reaped: Vec::new(),
                stopped: Vec::new(),
                adoptable: Vec::new(),
                deadline_ms: None,
            }
        );
    }

    let (change, proc_root) = setup("reap_locks", "events-unreadable");
    write_lock(&change, "{\"pid\":4243,\"startedAt\":1793872740000}", None);
    let events = change.join(".run").join("events");
    fs::create_dir_all(&events).expect("the events folder is created");
    let file = events.join("1.jsonl");
    fs::write(&file, [0xff]).expect("the invalid event bytes are written");
    let error = reap_change(&change, &check(&proc_root, false))
        .expect_err("an event file that cannot be read fails");
    assert!(matches!(error, PassError::Io { file, .. } if file.ends_with("1.jsonl")));
    assert_eq!(
        fs::read(&file).expect("the event file still reads"),
        [0xff],
        "the unreadable event file is left alone"
    );
}

/// Proves a change with no lock files has nothing to reap and no event file.
///
/// Covers: rust-loop/no-running-locks
#[test]
fn no_running_locks() {
    let (change, proc_root) = setup("reap_locks", "no-folder");
    let result =
        reap_change(&change, &check(&proc_root, false)).expect("a change without locks is reaped");
    assert_eq!(
        result,
        ChangeReap {
            reaped: Vec::new(),
            stopped: Vec::new(),
            adoptable: Vec::new(),
            deadline_ms: None,
        }
    );
    assert!(!change.join(".run").join("events").join("1.jsonl").exists());

    let (change, proc_root) = setup("reap_locks", "process-record-only");
    write_file(&change, ".run/running/1.process.json", "not json");
    let result = reap_change(&change, &check(&proc_root, false))
        .expect("a change with only a process record is reaped");
    assert_eq!(
        result,
        ChangeReap {
            reaped: Vec::new(),
            stopped: Vec::new(),
            adoptable: Vec::new(),
            deadline_ms: None,
        }
    );
    assert!(!change.join(".run").join("events").join("1.jsonl").exists());
}
