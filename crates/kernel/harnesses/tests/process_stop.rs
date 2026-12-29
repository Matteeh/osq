//! Process group stop tests: `TERM` ends a group, an ignored `TERM` is killed,
//! and a gone record is never signalled.

use osq_kernel_harnesses::{GroupStop, ProcessRecord, stop_process_group};
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The longest a program may take to exit after the stop returns.
const EXIT_LIMIT: Duration = Duration::from_secs(1);

/// The pause between two checks that a program exited.
const EXIT_POLL: Duration = Duration::from_millis(10);

/// The longest a program may take to become ready.
const READY_LIMIT: Duration = Duration::from_secs(10);

/// One row of the "Stopping a recorded group" table.
struct Row {
    /// The row's name.
    name: &'static str,
    /// The script handed to `/bin/sh -c`.
    script: &'static str,
    /// The row's grace.
    grace: Duration,
    /// What the stop gives for the row.
    result: GroupStop,
}

/// The rows of the "Stopping a recorded group" table, in table order.
const ROWS: &[Row] = &[
    Row {
        name: "term-ends",
        script: ": > ready; i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done",
        grace: Duration::from_secs(2),
        result: GroupStop::Ended,
    },
    Row {
        name: "ignored-term-is-killed",
        script: "trap '' TERM; : > ready; i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done",
        grace: Duration::from_millis(300),
        result: GroupStop::Killed,
    },
];

/// A counter that keeps each test's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("process_stop")
        .join(format!("{name}-{number}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// Starts one script as the leader of its own process group.
fn spawn_group(script: &str, folder: &Path) -> Child {
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .current_dir(folder)
        .process_group(0)
        .spawn()
        .expect("the row's script starts")
}

/// Reads a live process's start ticks from its stat file.
fn live_start_ticks(pid: u32) -> u64 {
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

/// Builds the record of one child that leads its own group.
fn record_for(child: &Child) -> ProcessRecord {
    let pid = child.id();
    ProcessRecord {
        pid,
        pgid: pid,
        start_ticks: Some(live_start_ticks(pid)),
    }
}

/// Waits until a program creates its ready file.
fn wait_ready(path: &Path) {
    let started = Instant::now();
    while !path.exists() {
        assert!(
            started.elapsed() < READY_LIMIT,
            "the program was not ready after {READY_LIMIT:?}"
        );
        sleep(EXIT_POLL);
    }
}

/// Waits at most one second for a child to exit and reaps it.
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

/// Covers: rust-harnesses/stopping-a-recorded-group
#[test]
fn stopping_a_recorded_group() {
    for row in ROWS {
        let folder = temporary_folder(row.name);
        let mut child = spawn_group(row.script, &folder);
        wait_ready(&folder.join("ready"));
        let record = record_for(&child);
        let result = stop_process_group(Path::new("/proc"), &record, row.grace);
        assert_eq!(row.result, result, "row {}", row.name);
        wait_exit(&mut child);
    }
}

/// Covers: rust-harnesses/stopping-a-recorded-group
#[test]
fn a_group_that_ends_within_the_grace_is_not_killed() {
    let folder = temporary_folder("slow-term");
    let script = "trap 'sleep 0.2; exit 0' TERM; : > ready; i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done";
    let mut child = spawn_group(script, &folder);
    wait_ready(&folder.join("ready"));
    let record = record_for(&child);
    let result = stop_process_group(Path::new("/proc"), &record, Duration::from_secs(2));
    assert_eq!(GroupStop::Ended, result);
    wait_exit(&mut child);
}

/// Covers: rust-harnesses/a-gone-record-is-not-signalled
#[test]
fn a_gone_record_is_not_signalled() {
    let folder = temporary_folder("gone");
    let mut child = spawn_group("exit 0", &folder);
    wait_exit(&mut child);
    let pid = child.id();
    let record = ProcessRecord {
        pid,
        pgid: pid,
        start_ticks: None,
    };
    let started = Instant::now();
    let result = stop_process_group(Path::new("/proc"), &record, Duration::from_secs(2));
    assert_eq!(GroupStop::Gone, result);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "the stop took {:?}",
        started.elapsed()
    );
}
