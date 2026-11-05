//! Process stall tests: a program that writes nothing for the stall time stops.

use osq_kernel_harnesses::{ProcessSpec, ProcessWatch, run_process_watched};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// The longest a row may take before the test calls the runner stuck.
const ROW_LIMIT: Duration = Duration::from_secs(5);

/// The grace every row gives the process runner.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// How long a row may write nothing before the runner stops it.
const STALL: Duration = Duration::from_millis(500);

/// One row of the "Stalls by output" table.
struct Row {
    /// The row's name.
    name: &'static str,
    /// The shell script handed to `/bin/sh -c`.
    script: &'static str,
    /// The row's timeout, or none.
    timeout: Option<Duration>,
    /// Whether the run stalls.
    stalled: bool,
    /// Whether the run times out.
    timed_out: bool,
}

/// The rows of the "Stalls by output" table, in table order.
const ROWS: &[Row] = &[
    Row {
        name: "silent-after-started",
        script: "echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done",
        timeout: None,
        stalled: true,
        timed_out: false,
    },
    Row {
        name: "ticks-keep-it-alive",
        script: "i=0; while [ $i -lt 10 ]; do echo tick; sleep 0.2; i=$((i+1)); done",
        timeout: None,
        stalled: false,
        timed_out: false,
    },
    Row {
        name: "timeout-passes-first",
        script: "echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done",
        timeout: Some(Duration::from_millis(200)),
        stalled: false,
        timed_out: true,
    },
    Row {
        name: "term-ignored",
        script: "trap '' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done",
        timeout: None,
        stalled: true,
        timed_out: false,
    },
];

/// A counter that keeps each row's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("process_stall")
        .join(format!("{name}-{number}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// Builds the process request for one row in a fresh folder.
fn row_spec(folder: &Path, row: &Row) -> ProcessSpec {
    ProcessSpec {
        program: "/bin/sh".to_owned(),
        args: vec!["-c".to_owned(), row.script.to_owned()],
        cwd: folder.to_path_buf(),
        env: BTreeMap::new(),
        timeout: row.timeout,
        kill_grace: KILL_GRACE,
    }
}

/// Runs one row and checks every value the table names.
fn assert_row(row: &Row) {
    let folder = temporary_folder(row.name);
    let watch = ProcessWatch {
        stall: Some(STALL),
        record: None,
    };
    let started = Instant::now();
    let outcome = run_process_watched(&row_spec(&folder, row), &watch, &mut |_line| {})
        .expect("the row's script starts");
    let elapsed = started.elapsed();
    assert_eq!(row.stalled, outcome.stalled, "row {}", row.name);
    assert_eq!(row.timed_out, outcome.timed_out, "row {}", row.name);
    assert!(elapsed < ROW_LIMIT, "row {} took {elapsed:?}", row.name);
}

/// Covers: rust-harnesses/stalls-by-output
#[test]
fn stalls_by_output() {
    for row in ROWS {
        assert_row(row);
    }
}

/// One row of the stall and timeout precedence checks.
struct PrecedenceRow {
    /// The row's name.
    name: &'static str,
    /// The shell script handed to `/bin/sh -c`.
    script: &'static str,
    /// The row's timeout.
    timeout: Duration,
    /// The row's stall.
    stall: Duration,
    /// Whether the run stalls.
    stalled: bool,
    /// Whether the run times out.
    timed_out: bool,
}

/// The precedence checks, in order, with a script that ignores `TERM`.
const PRECEDENCE_ROWS: &[PrecedenceRow] = &[
    PrecedenceRow {
        name: "stall-first",
        script: "trap '' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done",
        timeout: Duration::from_millis(500),
        stall: Duration::from_millis(200),
        stalled: true,
        timed_out: false,
    },
    PrecedenceRow {
        name: "timeout-first",
        script: "trap '' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done",
        timeout: Duration::from_millis(200),
        stall: Duration::from_millis(500),
        stalled: false,
        timed_out: true,
    },
];

/// Covers: rust-harnesses/stalls-by-output
#[test]
fn stall_and_timeout_keep_the_one_that_passed_first() {
    for row in PRECEDENCE_ROWS {
        let folder = temporary_folder(row.name);
        let spec = ProcessSpec {
            program: "/bin/sh".to_owned(),
            args: vec!["-c".to_owned(), row.script.to_owned()],
            cwd: folder,
            env: BTreeMap::new(),
            timeout: Some(row.timeout),
            kill_grace: KILL_GRACE,
        };
        let watch = ProcessWatch {
            stall: Some(row.stall),
            record: None,
        };
        let started = Instant::now();
        let outcome = run_process_watched(&spec, &watch, &mut |_line| {})
            .expect("the precedence script starts");
        let elapsed = started.elapsed();
        assert_eq!(row.stalled, outcome.stalled, "row {}", row.name);
        assert_eq!(row.timed_out, outcome.timed_out, "row {}", row.name);
        assert!(elapsed < ROW_LIMIT, "row {} took {elapsed:?}", row.name);
    }
}
