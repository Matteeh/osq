//! Detached process tests: output and exit go to files, limits stop the group,
//! the record names a live group, and a missing program starts nothing.

use osq_kernel_harnesses::{
    ProcessError, ProcessFiles, ProcessRecord, ProcessSpec, ProcessWatch, process_record_alive,
    read_process_record, run_process_detached,
};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// The grace every row gives the detached runner.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// The poll every call uses.
const POLL: Duration = Duration::from_millis(20);

/// The program every detached limit row starts.
const LIMIT_PROGRAM: &str = "i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done";

/// One row of the "Detached limits" table.
struct LimitRow {
    /// The row's timeout, or none.
    timeout: Option<Duration>,
    /// The row's stall, or none.
    stall: Option<Duration>,
    /// Whether the outcome is timed out.
    timed_out: bool,
    /// Whether the outcome is stalled.
    stalled: bool,
    /// The outcome's exit code.
    exit_code: i32,
}

/// The rows of the "Detached limits" table, in table order.
const LIMIT_ROWS: &[LimitRow] = &[
    LimitRow {
        timeout: Some(Duration::from_millis(300)),
        stall: None,
        timed_out: true,
        stalled: false,
        exit_code: 124,
    },
    LimitRow {
        timeout: None,
        stall: Some(Duration::from_millis(300)),
        timed_out: false,
        stalled: true,
        exit_code: 1,
    },
];

/// One row of the "Detached program not found" table.
struct MissingRow {
    /// The row's program name.
    program: &'static str,
    /// The row's `PATH`, or `None` when it is not set.
    path: Option<&'static str>,
}

/// The rows of the "Detached program not found" table, in table order.
const MISSING_ROWS: &[MissingRow] = &[
    MissingRow {
        program: "no-such-osq-program",
        path: Some("/usr/bin:/bin"),
    },
    MissingRow {
        program: "sh",
        path: None,
    },
    MissingRow {
        program: "./missing.sh",
        path: Some("/usr/bin:/bin"),
    },
];

/// A counter that keeps each test's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("process_detached")
        .join(format!("{name}-{number}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// Builds the process request for one row in a fresh folder.
fn spec(folder: &Path, program: &str, args: Vec<String>, timeout: Option<Duration>) -> ProcessSpec {
    ProcessSpec {
        program: program.to_owned(),
        args,
        cwd: folder.to_path_buf(),
        env: BTreeMap::new(),
        timeout,
        kill_grace: KILL_GRACE,
    }
}

/// Builds the limit request for one row in a fresh folder.
fn limit_spec(folder: &Path, row: &LimitRow) -> ProcessSpec {
    spec(
        folder,
        "/bin/sh",
        vec!["-c".to_owned(), LIMIT_PROGRAM.to_owned()],
        row.timeout,
    )
}

/// Covers: rust-harnesses/detached-output-goes-to-files
#[test]
fn detached_output_goes_to_files() {
    let folder = temporary_folder("output");
    let files = ProcessFiles::at(&folder.join("out").join("1"));
    let record = folder.join("task.process.json");
    let request = spec(
        &folder,
        "/bin/sh",
        vec![
            "-c".to_owned(),
            "echo one; echo; echo two; echo err >&2; exit 3".to_owned(),
        ],
        None,
    );
    let watch = ProcessWatch {
        stall: None,
        record: Some(record.clone()),
    };
    let mut lines = Vec::new();
    let outcome = run_process_detached(&request, &files, &watch, POLL, &mut |line| {
        lines.push(line.to_owned());
    })
    .expect("the detached program starts");
    assert_eq!(vec!["one".to_owned(), "two".to_owned()], lines);
    assert_eq!(3, outcome.exit_code);
    assert!(!outcome.timed_out);
    assert!(!outcome.stalled);
    assert_eq!("err\n", outcome.stderr);
    assert_eq!(
        "one\n\ntwo\n",
        fs::read_to_string(&files.stdout).expect("stdout is readable")
    );
    assert_eq!(
        "3\n",
        fs::read_to_string(&files.exit).expect("the exit file is readable")
    );
    assert!(!record.exists(), "the record is removed");
}

/// Covers: rust-harnesses/detached-limits
#[test]
fn detached_limits() {
    for row in LIMIT_ROWS {
        let folder = temporary_folder("limits");
        let files = ProcessFiles::at(&folder.join("out").join("1"));
        let record = folder.join("task.process.json");
        let request = limit_spec(&folder, row);
        let watch = ProcessWatch {
            stall: row.stall,
            record: Some(record.clone()),
        };
        let started = Instant::now();
        let outcome = run_process_detached(&request, &files, &watch, POLL, &mut |_| {})
            .expect("the detached program starts");
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "the run took {:?}",
            started.elapsed()
        );
        assert_eq!(row.timed_out, outcome.timed_out);
        assert_eq!(row.stalled, outcome.stalled);
        assert_eq!(row.exit_code, outcome.exit_code);
        assert!(!files.exit.exists(), "the stopped shell wrote no exit code");
        assert!(!record.exists(), "the record is removed");
    }
}

/// Covers: rust-harnesses/detached-record-while-running
#[test]
fn detached_record_while_running() {
    let folder = temporary_folder("record");
    let files = ProcessFiles::at(&folder.join("out").join("1"));
    let record = folder.join("task.process.json");
    let request = spec(
        &folder,
        "/bin/sh",
        vec![
            "-c".to_owned(),
            "echo started; i=0; while [ $i -lt 10 ]; do sleep 0.1; i=$((i+1)); done".to_owned(),
        ],
        None,
    );
    let watch = ProcessWatch {
        stall: None,
        record: Some(record.clone()),
    };
    let reader = record.clone();
    let mut seen: Option<(Option<ProcessRecord>, bool)> = None;
    let outcome = run_process_detached(&request, &files, &watch, POLL, &mut |line| {
        if line == "started" && seen.is_none() {
            let process = read_process_record(&reader);
            let alive = process
                .as_ref()
                .is_some_and(|process| process_record_alive(Path::new("/proc"), process));
            seen = Some((process, alive));
        }
    })
    .expect("the detached program starts");
    let (process, alive) = seen.expect("the started line arrived");
    let process = process.expect("the record is readable while the program runs");
    assert_eq!(process.pid, process.pgid);
    assert!(
        process.start_ticks.is_some(),
        "the live proc table has ticks"
    );
    assert!(alive, "the recorded process is alive");
    assert_eq!(0, outcome.exit_code);
    assert!(!record.exists(), "the record is removed");
}

/// Covers: rust-harnesses/detached-program-not-found
#[test]
fn detached_program_not_found() {
    for row in MISSING_ROWS {
        let folder = temporary_folder("missing");
        let files = ProcessFiles::at(&folder.join("out").join("1"));
        let mut request = spec(&folder, row.program, Vec::new(), None);
        if let Some(path) = row.path {
            request.env.insert("PATH".to_owned(), path.to_owned());
        }
        let watch = ProcessWatch::default();
        let result = run_process_detached(&request, &files, &watch, POLL, &mut |_| {});
        match result {
            Err(ProcessError::Spawn { program, message }) => {
                assert_eq!(row.program, program, "row {}", row.program);
                assert_eq!("program not found", message, "row {}", row.program);
            }
            Ok(outcome) => panic!("row {} started: {outcome:?}", row.program),
        }
        assert!(!files.stdout.exists(), "row {} created stdout", row.program);
    }
}

/// Covers: rust-harnesses/detached-program-not-found
#[test]
fn a_file_without_an_execute_bit_is_not_found() {
    let folder = temporary_folder("not-executable");
    let files = ProcessFiles::at(&folder.join("out").join("1"));
    let path = folder.join("plain.sh");
    fs::write(&path, "echo plain\n").expect("the plain file is written");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644))
        .expect("the plain file's mode is set");
    let request = spec(&folder, "./plain.sh", Vec::new(), None);
    let watch = ProcessWatch::default();
    let result = run_process_detached(&request, &files, &watch, POLL, &mut |_| {});
    match result {
        Err(ProcessError::Spawn { program, message }) => {
            assert_eq!("./plain.sh", program);
            assert_eq!("program not found", message);
        }
        Ok(outcome) => panic!("the plain file started: {outcome:?}"),
    }
    assert!(!files.stdout.exists(), "the plain file created stdout");
}

/// Covers: rust-harnesses/detached-program-found-on-the-path
#[test]
fn detached_program_found_on_the_path() {
    let folder = temporary_folder("on-path");
    let files = ProcessFiles::at(&folder.join("out").join("1"));
    let mut request = spec(
        &folder,
        "sh",
        vec!["-c".to_owned(), "echo found".to_owned()],
        None,
    );
    request
        .env
        .insert("PATH".to_owned(), "/usr/bin:/bin".to_owned());
    let watch = ProcessWatch::default();
    let mut lines = Vec::new();
    let outcome = run_process_detached(&request, &files, &watch, POLL, &mut |line| {
        lines.push(line.to_owned());
    })
    .expect("the program on the path starts");
    assert_eq!(vec!["found".to_owned()], lines);
    assert_eq!(0, outcome.exit_code);
}
