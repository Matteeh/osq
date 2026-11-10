//! Proves the loop stops each recorded process group whose task keeps no
//! running lock, records the stop, and never signals an unrecorded process.

mod pass_support;

use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use osq_core::event::{DeadReason, Event, StrayStoppedData};
use osq_core::parse_event_line;
use osq_kernel_loop::{ReapCheck, ReapedLock as LoopReapedLock, StoppedGroup, reap_change};
use pass_support::{active_change, scratch, write_file};

/// The program that outlives a stop request until its group is signalled.
const RUNNING: &str = "i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done";

/// The longest a program may take to exit after its group is stopped.
const EXIT_LIMIT: Duration = Duration::from_secs(1);

/// The pause between two checks that a program exited.
const EXIT_POLL: Duration = Duration::from_millis(10);

/// A fresh change folder and the real process table.
fn setup(test: &str, row: &str) -> PathBuf {
    active_change(&scratch(test, row), "001-a")
}

/// The current time in epoch milliseconds.
fn now_ms() -> i64 {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_millis();
    i64::try_from(millis).expect("the clock fits in i64")
}

/// The check every call uses, with the test standing in for the loop.
fn reap_check(lane_live: bool) -> ReapCheck<'static> {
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

/// Writes a task's process record for a program that leads its own group.
fn write_record(change: &Path, task: &str, pid: u32, ticks: Option<u64>) {
    let ticks = ticks.map_or_else(|| "null".to_owned(), |ticks| ticks.to_string());
    write_file(
        change,
        &format!(".run/running/{task}.process.json"),
        &format!("{{\"pid\":{pid},\"pgid\":{pid},\"startTicks\":{ticks}}}\n"),
    );
}

/// Writes a task's running lock.
fn write_lock(change: &Path, task: &str, pid: u32, started_at: i64) {
    write_file(
        change,
        &format!(".run/running/{task}.pid"),
        &format!("{{\"pid\":{pid},\"startedAt\":{started_at}}}\n"),
    );
}

/// Gives a task's process record path.
fn record_path(change: &Path, task: &str) -> PathBuf {
    change
        .join(".run")
        .join("running")
        .join(format!("{task}.process.json"))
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

/// Proves a record with no lock is stopped and recorded.
fn no_lock_stops(change: &Path) {
    let mut child = spawn_group(RUNNING, change);
    let pid = child.id();
    write_record(change, "1", pid, Some(start_ticks(pid)));
    let result = reap_change(change, &reap_check(false)).expect("the change is reaped");
    assert!(result.reaped.is_empty(), "no lock was reaped");
    assert_eq!(
        result.stopped,
        vec![StoppedGroup {
            folder: "001-a".to_owned(),
            task: "1".to_owned(),
            pid,
            pgid: pid,
        }]
    );
    wait_exit(&mut child);
    assert!(!record_path(change, "1").exists(), "the record is removed");
    assert_eq!(
        events(change, "1"),
        vec![Event::StrayStopped(StrayStoppedData {
            task: "1".to_owned(),
            pid,
            pgid: pid,
        })]
    );
}

/// Proves a record whose task keeps its lock is left alone.
fn kept_lock_leaves(change: &Path) {
    let mut child = spawn_group(RUNNING, change);
    let pid = child.id();
    let own_pid = std::process::id();
    write_record(change, "1", pid, Some(start_ticks(pid)));
    write_lock(change, "1", own_pid, now_ms());
    let before = fs::read(record_path(change, "1")).expect("the record reads");
    let result = reap_change(change, &reap_check(true)).expect("the change is reaped");
    assert_eq!(result.stopped, Vec::<StoppedGroup>::new());
    assert_running(&mut child);
    assert_eq!(
        fs::read(record_path(change, "1")).expect("the record still reads"),
        before,
        "the kept record is unchanged"
    );
    stop_child(&mut child);
}

/// Proves a record whose lock is reaped is stopped after the reaping event.
fn reaped_lock_stops(change: &Path) {
    let mut exited = spawn_group("exit 0", change);
    wait_exit(&mut exited);
    let mut child = spawn_group(RUNNING, change);
    let pid = child.id();
    let started_at = now_ms();
    write_record(change, "1", pid, Some(start_ticks(pid)));
    write_lock(change, "1", exited.id(), started_at);
    let result = reap_change(change, &reap_check(false)).expect("the change is reaped");
    assert_eq!(
        result.reaped,
        vec![LoopReapedLock {
            folder: "001-a".to_owned(),
            task: "1".to_owned(),
            reason: DeadReason::Crashed,
            pid: exited.id(),
            started_at,
        }]
    );
    assert_eq!(result.stopped.len(), 1, "the stray group is stopped");
    wait_exit(&mut child);
    let events = events(change, "1");
    assert!(
        matches!(events.first(), Some(Event::LockReaped(_))),
        "the reaping event comes first"
    );
    assert_eq!(
        events.last(),
        Some(&Event::StrayStopped(StrayStoppedData {
            task: "1".to_owned(),
            pid,
            pgid: pid,
        }))
    );
}

/// Proves "Stray groups by lock", every row: the recorded group is stopped
/// only when its task keeps no lock, and a reaped lock is stopped after it.
///
/// Covers: rust-loop/stray-groups-by-lock
#[test]
fn stray_groups_by_lock() {
    no_lock_stops(&setup("reap_strays", "no-lock"));
    kept_lock_leaves(&setup("reap_strays", "kept-lock"));
    reaped_lock_stops(&setup("reap_strays", "reaped-lock"));
}

/// Proves a record whose process has ended is removed without a signal or an
/// event.
///
/// Covers: rust-loop/a-gone-record-is-removed
#[test]
fn a_gone_record_is_removed() {
    let change = setup("reap_strays", "gone");
    let mut child = spawn_group("exit 0", &change);
    wait_exit(&mut child);
    write_record(&change, "1", child.id(), None);
    let result = reap_change(&change, &reap_check(false)).expect("the change is reaped");
    assert_eq!(result.stopped, Vec::<StoppedGroup>::new());
    assert!(!record_path(&change, "1").exists(), "the record is removed");
    assert!(events(&change, "1").is_empty(), "no event is written");
}

/// Proves a process with no record is never signalled, even when a lock is
/// reaped.
///
/// Covers: rust-loop/an-unrecorded-stray-survives
#[test]
fn an_unrecorded_stray_survives() {
    let change = setup("reap_strays", "unrecorded");
    let mut child = spawn_group(RUNNING, &change);
    let mut exited = spawn_group("exit 0", &change);
    wait_exit(&mut exited);
    let started_at = now_ms();
    write_lock(&change, "1", exited.id(), started_at);
    let result = reap_change(&change, &reap_check(false)).expect("the change is reaped");
    assert_eq!(
        result.reaped,
        vec![LoopReapedLock {
            folder: "001-a".to_owned(),
            task: "1".to_owned(),
            reason: DeadReason::Crashed,
            pid: exited.id(),
            started_at,
        }]
    );
    assert_eq!(result.stopped, Vec::<StoppedGroup>::new());
    assert_running(&mut child);
    let events = events(&change, "1");
    assert!(
        events
            .iter()
            .all(|event| !matches!(event, Event::StrayStopped(_))),
        "no stray_stopped line is written"
    );
    stop_child(&mut child);
}
