//! Process group tests: every program leads its group and dies with it.

use osq_kernel_harnesses::{ProcessSpec, run_process};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The longest a row may take before the test calls the runner stuck.
const ROW_LIMIT: Duration = Duration::from_secs(5);

/// The longest the test waits for a killed child to disappear.
const GONE_LIMIT: Duration = Duration::from_secs(1);

/// The pause between two checks that a pid is gone.
const GONE_POLL: Duration = Duration::from_millis(10);

/// The grace every row gives the process runner.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// A child that ignores `TERM` and winds down within ten seconds on its own.
const CHILD: &str =
    "trap '' TERM; echo $$ > child.pid; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done";

/// Waits for the child to write its pid before the script goes on.
const WAIT_FOR_PID: &str =
    "i=0; while [ ! -s child.pid ] && [ $i -lt 100 ]; do sleep 0.01; i=$((i+1)); done";

/// One row of the "A group dies with its program" table.
struct Row {
    /// The row's name.
    name: &'static str,
    /// The shell script handed to `/bin/sh -c`.
    script: String,
    /// The row's timeout, or none.
    timeout: Option<Duration>,
    /// Whether the run times out.
    timed_out: bool,
}

/// A counter that keeps each row's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("process_groups")
        .join(format!("{name}-{number}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// Builds the process request for one row in a fresh folder.
fn row_spec(folder: &Path, row: &Row) -> ProcessSpec {
    ProcessSpec {
        program: "/bin/sh".to_owned(),
        args: vec!["-c".to_owned(), row.script.clone()],
        cwd: folder.to_path_buf(),
        env: BTreeMap::new(),
        timeout: row.timeout,
        kill_grace: KILL_GRACE,
    }
}

/// Reads the pid the child wrote.
fn child_pid(folder: &Path) -> u32 {
    let text = fs::read_to_string(folder.join("child.pid")).expect("the child wrote its pid");
    text.trim().parse().expect("the child pid is a number")
}

/// Whether one pid is still alive, as `kill -0` reports it.
fn alive(pid: u32) -> bool {
    Command::new("kill")
        .arg("-0")
        .arg(pid.to_string())
        .status()
        .expect("kill -0 runs")
        .success()
}

/// Waits at most one second for a pid to disappear.
fn wait_gone(pid: u32) {
    let started = Instant::now();
    while alive(pid) {
        assert!(
            started.elapsed() < GONE_LIMIT,
            "pid {pid} is still alive after {GONE_LIMIT:?}"
        );
        sleep(GONE_POLL);
    }
}

/// Runs one row and checks every value the table names.
fn assert_row(row: &Row) {
    let folder = temporary_folder(row.name);
    let started = Instant::now();
    let outcome =
        run_process(&row_spec(&folder, row), &mut |_line| {}).expect("the row's script starts");
    let elapsed = started.elapsed();
    assert_eq!(row.timed_out, outcome.timed_out, "row {}", row.name);
    assert!(elapsed < ROW_LIMIT, "row {} took {elapsed:?}", row.name);
    wait_gone(child_pid(&folder));
}

/// Covers: rust-harnesses/a-group-dies-with-its-program
#[test]
fn a_group_dies_with_its_program() {
    let waits = Row {
        name: "waits",
        script: format!("/bin/sh -c '{CHILD}' & {WAIT_FOR_PID}; wait"),
        timeout: Some(Duration::from_millis(300)),
        timed_out: true,
    };
    let exits = Row {
        name: "exits",
        script: format!("/bin/sh -c '{CHILD}' & {WAIT_FOR_PID}"),
        timeout: None,
        timed_out: false,
    };
    assert_row(&waits);
    assert_row(&exits);
}
