//! Proves the loop leaves a crashed lock whose task has output files for
//! adoption, and stops a recorded verify exactly when no run keeps the change.

mod pass_support;

use std::fs::{self, OpenOptions};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use osq_core::event::{DeadReason, Event, StrayStoppedData};
use osq_core::parse_event_line;
use osq_kernel_loop::{ReapCheck, ReapedLock, StoppedGroup, reap_change};
use pass_support::{active_change, scratch, write_file};

/// The program that outlives a stop request until its group is signalled.
const RUNNING: &str = "i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done";

/// The pass time every fake proc check uses.
const NOW: i64 = 1_793_872_800_000;

/// The stale limit in milliseconds.
const STALE_MS: i64 = 2_700_000;

/// The longest a program may take to exit after its group is stopped.
const EXIT_LIMIT: Duration = Duration::from_secs(1);

/// The pause between two checks that a program exited.
const EXIT_POLL: Duration = Duration::from_millis(10);

/// A scratch change and a fake proc root holding only pid 4242.
fn proc_setup(test: &str, row: &str) -> (PathBuf, PathBuf) {
    let root = scratch(test, row);
    let change = active_change(&root, "001-a");
    let proc_root = root.join("proc");
    fs::create_dir_all(proc_root.join("4242")).expect("the fake proc folder is created");
    (change, proc_root)
}

/// A fresh change folder and the real process table.
fn real_setup(test: &str, row: &str) -> PathBuf {
    active_change(&scratch(test, row), "001-a")
}

/// Writes a change's `1.pid` and sets its modified time.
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

/// Writes an empty task output file.
fn write_output(change: &Path) {
    write_file(change, ".run/output/1.jsonl", "");
}

/// The fake proc check every "Locks left for adoption" row uses.
fn proc_check(proc_root: &Path) -> ReapCheck<'_> {
    ReapCheck {
        proc_root,
        own_pid: 4300,
        lane_live: false,
        stale: Duration::from_secs(2700),
        grace: Duration::from_secs(2),
        now_ms: NOW,
    }
}

/// One "Locks left for adoption" row.
struct LockRow {
    /// The row's name.
    name: &'static str,
    /// The pid and start time its lock holds.
    lock: (u32, i64),
    /// Whether the change holds `.run/output/1.jsonl`.
    output: bool,
    /// The lock's expected reaping, when it is reaped.
    reaped: Option<(DeadReason, u32, i64)>,
    /// The change's expected adoptable tasks.
    adoptable: &'static [&'static str],
    /// The change's expected deadline, when it keeps the lock.
    deadline: Option<i64>,
}

/// The "Locks left for adoption" table.
fn lock_rows() -> Vec<LockRow> {
    vec![
        LockRow {
            name: "missing-holder-adoptable",
            lock: (4243, NOW - 60_000),
            output: true,
            reaped: None,
            adoptable: &["1"],
            deadline: Some(NOW + STALE_MS - 60_000),
        },
        LockRow {
            name: "own-dead-lane-adoptable",
            lock: (4300, NOW - 60_000),
            output: true,
            reaped: None,
            adoptable: &["1"],
            deadline: Some(NOW + STALE_MS - 60_000),
        },
        LockRow {
            name: "missing-holder-no-output",
            lock: (4243, NOW - 60_000),
            output: false,
            reaped: Some((DeadReason::Crashed, 4243, NOW - 60_000)),
            adoptable: &[],
            deadline: None,
        },
        LockRow {
            name: "stale-adoptable",
            lock: (4243, NOW - 2_701_000),
            output: true,
            reaped: Some((DeadReason::Timeout, 4243, NOW - 2_701_000)),
            adoptable: &[],
            deadline: None,
        },
        LockRow {
            name: "live-holder-adoptable",
            lock: (4242, NOW - 60_000),
            output: true,
            reaped: None,
            adoptable: &[],
            deadline: Some(NOW + STALE_MS - 60_000),
        },
    ]
}

/// Proves one "Locks left for adoption" row.
fn check_lock_row(row: &LockRow) {
    let (change, proc_root) = proc_setup("reap_adoption", row.name);
    let text = format!("{{\"pid\":{},\"startedAt\":{}}}", row.lock.0, row.lock.1);
    let path = write_lock(&change, &text, None);
    let before = fs::read(&path).expect("the lock reads before reaping");
    if row.output {
        write_output(&change);
    }
    let result =
        reap_change(&change, &proc_check(&proc_root)).expect("the change's locks are checked");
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
    assert_eq!(result.adoptable, row.adoptable, "{}: adoptable", row.name);
    assert_eq!(result.deadline_ms, row.deadline, "{}: deadline", row.name);
    assert_eq!(
        result.stopped,
        Vec::<StoppedGroup>::new(),
        "{}: stopped",
        row.name
    );
    assert_eq!(
        fs::read(&path).expect("the lock still reads"),
        before,
        "{}: the lock is unchanged",
        row.name
    );
    if row.reaped.is_none() {
        assert!(
            !change.join(".run").join("events").join("1.jsonl").exists(),
            "{}: no event file",
            row.name
        );
    }
}

/// Proves "Locks left for adoption", every row: a crashed lock whose task has
/// output is kept and listed, while a timeout or a missing output is reaped.
///
/// Covers: rust-loop/locks-left-for-adoption
#[test]
fn locks_left_for_adoption() {
    for row in lock_rows() {
        check_lock_row(&row);
    }
}

/// The current time in epoch milliseconds.
fn now_ms() -> i64 {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_millis();
    i64::try_from(millis).expect("the clock fits in i64")
}

/// The real proc check every "Records of an adoptable lock" row uses.
fn real_check(lane_live: bool) -> ReapCheck<'static> {
    ReapCheck {
        proc_root: Path::new("/proc"),
        own_pid: std::process::id(),
        lane_live,
        stale: Duration::from_secs(2700),
        grace: Duration::from_secs(2),
        now_ms: now_ms(),
    }
}

/// Starts one script as the leader of its own process group.
fn spawn_group(script: &str, folder: &Path) -> Child {
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .current_dir(folder)
        .process_group(0)
        .spawn()
        .expect("the program starts")
}

/// Reads a live process's start ticks, field 22 of its stat file.
fn start_ticks(pid: u32) -> u64 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("the pid has a stat file");
    let mut fields = stat
        .rsplit_once(')')
        .expect("a stat file has a command field")
        .1
        .split_whitespace();
    fields.next().expect("a stat file has a state field");
    fields.next().expect("a stat file has a parent field");
    fields
        .nth(17)
        .expect("a stat file has a start field")
        .parse()
        .expect("the start field is a number")
}

/// Writes a process record for a program that leads its own group.
fn write_record(change: &Path, name: &str, pid: u32, ticks: u64) {
    write_file(
        change,
        &format!(".run/running/{name}"),
        &format!("{{\"pid\":{pid},\"pgid\":{pid},\"startTicks\":{ticks}}}\n"),
    );
}

/// Writes a task's running lock from a pid and its start time.
fn write_live_lock(change: &Path, pid: u32) {
    write_file(
        change,
        ".run/running/1.pid",
        &format!("{{\"pid\":{pid},\"startedAt\":{}}}\n", now_ms()),
    );
}

/// Gives a task's process record path.
fn record_path(change: &Path, name: &str) -> PathBuf {
    change.join(".run").join("running").join(name)
}

/// Reads a task's events, in line order.
fn events(change: &Path, task: &str) -> Vec<Event> {
    let path = change
        .join(".run")
        .join("events")
        .join(format!("{task}.jsonl"));
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .map(|line| parse_event_line(line).expect("the event line reads").event)
        .collect()
}

/// Waits at most one second for a program to exit and reaps it.
fn wait_exit(child: &mut Child) {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return,
            Ok(None) => {
                assert!(
                    started.elapsed() < EXIT_LIMIT,
                    "pid {} is still alive after {EXIT_LIMIT:?}",
                    child.id()
                );
                sleep(EXIT_POLL);
            }
            Err(error) => panic!("cannot wait for pid {}: {error}", child.id()),
        }
    }
}

/// Proves a program is still running.
fn assert_running(child: &mut Child) {
    let state = child.try_wait().expect("the program's state reads");
    assert!(state.is_none(), "pid {} exited", child.id());
}

/// Kills a program a test left running and reaps it.
fn stop_child(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// What a "Records of an adoptable lock" row's lock holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LockPid {
    /// A pid that has exited.
    Exited,
    /// The test's own pid.
    Own,
    /// No lock at all.
    None,
}

/// One "Records of an adoptable lock" row.
struct RecordRow {
    /// The row's name and its record file's name.
    name: &'static str,
    /// The record file's name.
    file: &'static str,
    /// What the row's lock holds.
    lock: LockPid,
    /// Whether the loop has a live lane for the change.
    lane_live: bool,
    /// Whether the change holds an empty `.run/output/1.jsonl`.
    output: bool,
    /// The change's expected adoptable tasks.
    adoptable: &'static [&'static str],
    /// The stopped group's task, when one is stopped.
    stopped: Option<&'static str>,
}

/// The "Records of an adoptable lock" table.
fn record_rows() -> Vec<RecordRow> {
    vec![
        RecordRow {
            name: "harness-of-adoptable",
            file: "1.process.json",
            lock: LockPid::Exited,
            lane_live: false,
            output: true,
            adoptable: &["1"],
            stopped: None,
        },
        RecordRow {
            name: "verify-of-adoptable",
            file: "1.verify.process.json",
            lock: LockPid::Exited,
            lane_live: false,
            output: true,
            adoptable: &["1"],
            stopped: Some("1"),
        },
        RecordRow {
            name: "verify-of-live-lock",
            file: "1.verify.process.json",
            lock: LockPid::Own,
            lane_live: true,
            output: true,
            adoptable: &[],
            stopped: None,
        },
        RecordRow {
            name: "verify-of-another-task",
            file: "2.verify.process.json",
            lock: LockPid::Own,
            lane_live: true,
            output: true,
            adoptable: &[],
            stopped: None,
        },
        RecordRow {
            name: "verify-without-lock",
            file: "2.verify.process.json",
            lock: LockPid::None,
            lane_live: false,
            output: false,
            adoptable: &[],
            stopped: Some("2"),
        },
    ]
}

/// Proves one "Records of an adoptable lock" row.
fn check_record_row(row: &RecordRow) {
    let change = real_setup("reap_adoption", row.name);
    let mut exited = spawn_group("exit 0", &change);
    wait_exit(&mut exited);
    let mut child = spawn_group(RUNNING, &change);
    let pid = child.id();
    write_record(&change, row.file, pid, start_ticks(pid));
    match row.lock {
        LockPid::Exited => write_live_lock(&change, exited.id()),
        LockPid::Own => write_live_lock(&change, std::process::id()),
        LockPid::None => {}
    }
    if row.output {
        write_output(&change);
    }
    let record = record_path(&change, row.file);
    let before = fs::read(&record).expect("the record reads");
    let result = reap_change(&change, &real_check(row.lane_live)).expect("the change is checked");
    assert!(result.reaped.is_empty(), "{}: nothing reaped", row.name);
    assert_eq!(result.adoptable, row.adoptable, "{}: adoptable", row.name);
    if let Some(task) = row.stopped {
        assert_eq!(
            result.stopped,
            vec![StoppedGroup {
                folder: "001-a".to_owned(),
                task: task.to_owned(),
                pid,
                pgid: pid,
            }],
            "{}: stopped",
            row.name
        );
        wait_exit(&mut child);
        assert!(!record.exists(), "{}: the record is removed", row.name);
        assert_eq!(
            events(&change, task),
            vec![Event::StrayStopped(StrayStoppedData {
                task: task.to_owned(),
                pid,
                pgid: pid,
            })],
            "{}: the stop is recorded",
            row.name
        );
    } else {
        assert_eq!(result.stopped, Vec::<StoppedGroup>::new(), "{}", row.name);
        assert_running(&mut child);
        assert_eq!(
            fs::read(&record).expect("the record still reads"),
            before,
            "{}: the kept record is unchanged",
            row.name
        );
    }
    stop_child(&mut child);
}

/// Proves "Records of an adoptable lock", every row: a harness of an adoptable
/// lock is left alone, while a verify is a stray unless a run keeps the change.
///
/// Covers: rust-loop/records-of-an-adoptable-lock
#[test]
fn records_of_an_adoptable_lock() {
    for row in record_rows() {
        check_record_row(&row);
    }
}
