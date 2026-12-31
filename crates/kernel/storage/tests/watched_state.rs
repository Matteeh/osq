//! Proves what runs in a change, how event files are read on, and what a watcher passes over.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use osq_kernel_storage::{
    ChangeState, EventStream, StateFileError, TaskHolder, TaskLock, is_state_bookkeeping,
};

/// A fresh scratch folder for one test row.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("watched_state")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the scratch folder");
    folder
}

/// Writes a file with text, creating its parent folders.
fn write(path: &Path, text: &str) {
    write_bytes(path, text.as_bytes());
}

/// Writes a file with raw bytes, creating its parent folders.
fn write_bytes(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(
        path.parent()
            .expect("get the fixture file's parent directory"),
    )
    .expect("create the fixture file's parent directory");
    fs::write(path, bytes).expect("write the fixture file");
}

/// Gives when `path` was last written in epoch milliseconds.
fn written_ms(path: &Path) -> i64 {
    let modified = fs::metadata(path)
        .expect("the fixture file has metadata")
        .modified()
        .expect("the fixture file has a modification time");
    match modified.duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_millis()).expect("the time fits in an i64"),
        Err(error) => {
            -i64::try_from(error.duration().as_millis()).expect("the time fits in an i64")
        }
    }
}

/// Asserts an error names `file` and displays the file with its message.
fn assert_state_file_error(error: &StateFileError, file: &Path) {
    assert_eq!(error.file, file, "the error names the file");
    assert!(
        !error.message.is_empty(),
        "the error holds the operating system's message"
    );
    assert_eq!(
        error.to_string(),
        format!("{}: {}", file.display(), error.message),
        "the error displays as <file>: <message>"
    );
    assert_eq!(error, &error.clone(), "clone");
    assert!(!format!("{error:?}").is_empty(), "debug");
}

/// Proves the locks and process records a change's `.run/running/` holds.
///
/// Covers: rust-storage/what-runs-in-a-change
#[test]
fn what_runs_in_a_change() {
    let empty = scratch("what_runs_empty");
    let empty_state = ChangeState::at(&empty);
    assert_eq!(
        empty_state
            .task_locks()
            .expect("read the empty change's locks"),
        Vec::<TaskLock>::new()
    );
    assert_eq!(
        empty_state
            .process_records()
            .expect("read the empty change's process records"),
        Vec::<(String, PathBuf)>::new()
    );

    let change = scratch("what_runs");
    let running = change.join(".run/running");
    write(&running.join("3.pid"), "{\"pid\":-1,\"startedAt\":5}");
    write(&running.join("2.pid"), "{\"pid\":12}");
    write(
        &running.join("10.pid"),
        "{\"startedAt\":5,\"pid\":13,\"a\":[1,2]}",
    );
    write(&running.join("1.pid"), "{\"pid\":12,\"startedAt\":-5}");
    write(&running.join("2.verify.process.json"), "{}");
    write(&running.join("1.process.json"), "{}");
    write(&running.join("other"), "");
    let state = ChangeState::at(&change);
    let locks = state.task_locks().expect("read the task locks");
    let expected_locks = vec![
        TaskLock {
            task: String::from("1"),
            holder: Some(TaskHolder {
                pid: 12,
                started_at: -5,
            }),
            started_at: -5,
        },
        TaskLock {
            task: String::from("10"),
            holder: Some(TaskHolder {
                pid: 13,
                started_at: 5,
            }),
            started_at: 5,
        },
        TaskLock {
            task: String::from("2"),
            holder: None,
            started_at: written_ms(&running.join("2.pid")),
        },
        TaskLock {
            task: String::from("3"),
            holder: None,
            started_at: written_ms(&running.join("3.pid")),
        },
    ];
    assert_eq!(locks, expected_locks, "the locks");
    assert_eq!(
        state.process_records().expect("read the process records"),
        vec![
            (String::from("1"), running.join("1.process.json")),
            (
                String::from("2.verify"),
                running.join("2.verify.process.json")
            ),
        ],
        "the process records"
    );
}

/// Proves unreadable state files give errors that name the file.
///
/// Covers: rust-storage/state-that-cannot-be-read
#[test]
fn state_that_cannot_be_read() {
    let blocked = scratch("unreadable_running");
    write(&blocked.join(".run/running"), "not a folder");
    let blocked_state = ChangeState::at(&blocked);
    assert_state_file_error(
        &blocked_state
            .task_locks()
            .expect_err("a running file is not a folder"),
        &blocked.join(".run/running"),
    );
    assert_state_file_error(
        &blocked_state
            .process_records()
            .expect_err("a running file is not a folder"),
        &blocked.join(".run/running"),
    );

    let bad_pid = scratch("unreadable_pid");
    write_bytes(&bad_pid.join(".run/running/1.pid"), &[0xff]);
    let bad_pid_state = ChangeState::at(&bad_pid);
    assert_state_file_error(
        &bad_pid_state
            .task_locks()
            .expect_err("a pid with bad bytes cannot be read"),
        &bad_pid.join(".run/running/1.pid"),
    );

    let bad_events = scratch("unreadable_events");
    write_bytes(&bad_events.join(".run/events/1.jsonl"), &[0xff]);
    let bad_events_state = ChangeState::at(&bad_events);
    assert_state_file_error(
        &bad_events_state
            .try_events(EventStream::Task("1"))
            .expect_err("events with bad bytes cannot be read"),
        &bad_events.join(".run/events/1.jsonl"),
    );
    assert_eq!(
        bad_events_state
            .try_events(EventStream::Change)
            .expect("a missing change stream is none"),
        None
    );
}

/// Proves an event file's names, size, line starts and reads from an offset.
///
/// Covers: rust-storage/an-event-file-read-on
#[test]
fn an_event_file_read_on() {
    let change = scratch("event_file_read_on");
    let events = change.join(".run/events");
    write(&events.join("change.jsonl"), "one\ntwo\nth");
    write(&events.join("1.jsonl"), "");
    write(&events.join("notes.txt"), "notes\n");
    fs::create_dir_all(events.join("2.jsonl")).expect("put a folder at an event file name");
    let state = ChangeState::at(&change);
    assert_eq!(
        state.event_file_names(),
        vec![String::from("1.jsonl"), String::from("change.jsonl")]
    );
    let mut file = state
        .open_event_file("change.jsonl")
        .expect("open the change event file");
    assert_eq!(file.size(), 10, "the file's size");
    for offset in [0, 4, 8] {
        assert!(
            file.starts_line(offset).expect("check a line start"),
            "{offset} starts a line"
        );
    }
    for offset in [1, 3] {
        assert!(
            !file.starts_line(offset).expect("check a line start"),
            "{offset} does not start a line"
        );
    }
    assert!(
        !file.starts_line(10).expect("check the end offset"),
        "the end offset does not follow a newline"
    );
    assert!(
        file.starts_line(11).is_err(),
        "an offset past the end is an error"
    );
    assert_eq!(
        file.read_from(10).expect("read from the end"),
        Vec::<u8>::new(),
        "no bytes from the end"
    );
    assert!(
        file.read_from(11).is_err(),
        "reading past the end is an error"
    );
    assert_eq!(
        file.read_from(4).expect("read from 4"),
        b"two\nth".to_vec(),
        "bytes from 4"
    );
    assert_eq!(
        file.read_from(0).expect("read from 0"),
        b"one\ntwo\nth".to_vec(),
        "bytes from 0"
    );
    assert!(
        state.open_event_file("3.jsonl").is_err(),
        "opening a missing event file is an error"
    );
}

/// Proves the watched folder and the files a watcher passes over.
///
/// Covers: rust-storage/files-a-watcher-passes-over
#[test]
fn files_a_watcher_passes_over() {
    let state = ChangeState::at(Path::new("a/001-b"));
    assert_eq!(state.watched_folder(), PathBuf::from("a/001-b/.run"));
    let watched = state.watched_folder();
    let rows = [
        ("delivery.lock", true),
        ("delivered/inbox.json", true),
        ("output/2.jsonl", true),
        ("events/2.jsonl", false),
        ("done/2", false),
        ("running/2.pid", false),
    ];
    for (relative, expected) in rows {
        assert_eq!(
            is_state_bookkeeping(&watched.join(relative)),
            expected,
            "{relative}"
        );
    }
    assert!(!is_state_bookkeeping(Path::new("a/001-b/output/2.jsonl")));
    assert!(!is_state_bookkeeping(Path::new("a/001-b/delivered/2")));
}
