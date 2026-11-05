//! Process record tests: a run writes its record, readers parse it, and a
//! reused pid counts as gone.

use osq_kernel_harnesses::{
    ProcessRecord, ProcessSpec, ProcessWatch, process_record_alive, read_process_record,
    run_process_watched,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// The grace the running record row gives the process runner.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// One row of the "Record files" table.
struct FileRow {
    /// The row's name.
    name: &'static str,
    /// The file's text, or `None` for a missing file.
    text: Option<&'static str>,
    /// What reading the file gives.
    expected: Option<ProcessRecord>,
}

/// The rows of the "Record files" table, in table order.
const FILE_ROWS: &[FileRow] = &[
    FileRow {
        name: "with-ticks",
        text: Some("{\"pid\":42,\"pgid\":42,\"startTicks\":9001}\n"),
        expected: Some(ProcessRecord {
            pid: 42,
            pgid: 42,
            start_ticks: Some(9001),
        }),
    },
    FileRow {
        name: "without-ticks",
        text: Some("{\"pid\":42,\"pgid\":40,\"startTicks\":null}\n"),
        expected: Some(ProcessRecord {
            pid: 42,
            pgid: 40,
            start_ticks: None,
        }),
    },
    FileRow {
        name: "without-pgid",
        text: Some("{\"pid\":42}\n"),
        expected: None,
    },
    FileRow {
        name: "not-json",
        text: Some("not json\n"),
        expected: None,
    },
    FileRow {
        name: "missing",
        text: None,
        expected: None,
    },
];

/// One row of the "Liveness by the proc table" table.
struct LiveRow {
    /// The row's name.
    name: &'static str,
    /// The record to test.
    record: ProcessRecord,
    /// Whether the record names a live process.
    alive: bool,
}

/// The rows of the "Liveness by the proc table" table, in table order.
const LIVE_ROWS: &[LiveRow] = &[
    LiveRow {
        name: "same-start",
        record: ProcessRecord {
            pid: 42,
            pgid: 42,
            start_ticks: Some(9001),
        },
        alive: true,
    },
    LiveRow {
        name: "other-start",
        record: ProcessRecord {
            pid: 42,
            pgid: 42,
            start_ticks: Some(1234),
        },
        alive: false,
    },
    LiveRow {
        name: "no-start",
        record: ProcessRecord {
            pid: 42,
            pgid: 42,
            start_ticks: None,
        },
        alive: true,
    },
    LiveRow {
        name: "other-pid",
        record: ProcessRecord {
            pid: 43,
            pgid: 43,
            start_ticks: Some(9001),
        },
        alive: false,
    },
];

/// A counter that keeps each test's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("process_records")
        .join(format!("{name}-{number}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent folder"))
        .expect("the parent folder is created");
    fs::write(path, text).expect("the file is written");
}

/// Reads a live process's start ticks from its stat file.
fn live_start_ticks(pid: u32) -> Option<u64> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace();
    fields.next()?;
    fields.next()?;
    fields.nth(17)?.parse().ok()
}

/// Covers: rust-harnesses/record-while-running
#[test]
fn record_while_running() {
    let folder = temporary_folder("running");
    let record_path = folder.join("running").join("task.process.json");
    let spec = ProcessSpec {
        program: "/bin/sh".to_owned(),
        args: vec![
            "-c".to_owned(),
            "echo started; i=0; while [ $i -lt 20 ]; do sleep 0.1; i=$((i+1)); done".to_owned(),
        ],
        cwd: folder,
        env: BTreeMap::new(),
        timeout: None,
        kill_grace: KILL_GRACE,
    };
    let watch = ProcessWatch {
        stall: None,
        record: Some(record_path.clone()),
    };
    let (sender, receiver) = mpsc::channel();
    let reader_path = record_path.clone();
    let reader = thread::spawn(move || {
        receiver.recv().expect("the started line arrives");
        let record = read_process_record(&reader_path);
        let ticks = record
            .as_ref()
            .and_then(|record| live_start_ticks(record.pid));
        (record, ticks)
    });
    let mut sent = false;
    let outcome = run_process_watched(&spec, &watch, &mut |line| {
        if line == "started" && !sent {
            sent = true;
            sender.send(()).expect("the reading thread waits");
        }
    })
    .expect("the running script starts");
    let (record, ticks) = reader.join().expect("the reading thread ends");
    let record = record.expect("the record is readable while the program runs");
    assert_eq!(record.pid, record.pgid);
    assert_eq!(
        record.start_ticks, ticks,
        "the live proc table has the ticks"
    );
    assert!(
        record.start_ticks.is_some(),
        "the live proc table has ticks"
    );
    assert_eq!(0, outcome.exit_code);
    assert!(!outcome.stalled);
    assert!(!outcome.timed_out);
    assert!(!record_path.exists(), "the record is removed after the run");
}

/// Covers: rust-harnesses/record-files
#[test]
fn record_files() {
    let folder = temporary_folder("files");
    for row in FILE_ROWS {
        let path = folder.join(format!("{}.json", row.name));
        if let Some(text) = row.text {
            write(&path, text);
        }
        assert_eq!(row.expected, read_process_record(&path), "row {}", row.name);
    }
}

/// Covers: rust-harnesses/liveness-by-the-proc-table
#[test]
fn liveness_by_the_proc_table() {
    let root = temporary_folder("proc");
    write(
        &root.join("42").join("stat"),
        "42 (sh) S 1 42 42 0 -1 4194304 0 0 0 0 0 0 0 0 20 0 1 0 9001 0 0",
    );
    for row in LIVE_ROWS {
        assert_eq!(
            row.alive,
            process_record_alive(&root, &row.record),
            "row {}",
            row.name
        );
    }
}
