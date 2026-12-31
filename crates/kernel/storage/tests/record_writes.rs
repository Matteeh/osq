//! Proves writing records and keeping the records of an ended attempt.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::{DeadData, DeadReason};
use osq_core::{Envelope, Event, event_line};
use osq_kernel_storage::{ChangeState, EventStream, StateRecord};

/// A fresh scratch folder for one test row.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("record_writes")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the scratch folder");
    folder
}

/// Writes a file with text, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(
        path.parent()
            .expect("get the fixture file's parent directory"),
    )
    .expect("create the fixture file's parent directory");
    fs::write(path, text).expect("write the fixture file");
}

/// A `dead` event envelope for task 2.
fn dead_event() -> Envelope {
    Envelope {
        timestamp: String::from("2026-10-17T10:00:00.000Z"),
        event: Event::Dead(DeadData {
            task: String::from("2"),
            reason: DeadReason::VerifyRed,
        }),
    }
}

/// Proves a record and its event are written together, and neither leaks on failure.
///
/// Covers: rust-storage/a-record-with-its-event
#[test]
fn a_record_with_its_event() {
    let change = scratch("a_record_with_its_event");
    let state = ChangeState::at(&change);
    let event = dead_event();
    state
        .write(StateRecord::Dead("2"), "first")
        .expect("write the first text");
    state
        .write_with_event(
            StateRecord::Dead("2"),
            "second",
            EventStream::Task("2"),
            &event,
        )
        .expect("write the second text with its event");
    assert_eq!(
        state.read(StateRecord::Dead("2")),
        Some(String::from("second"))
    );
    assert_eq!(
        fs::read_to_string(change.join(".run/events/2.jsonl")).expect("read the task stream"),
        format!("{}\n", event_line(&event))
    );

    let blocked = scratch("a_record_with_its_event_blocked");
    fs::create_dir_all(blocked.join(".run/dead/2.md")).expect("put a folder at the record path");
    let result = ChangeState::at(&blocked).write_with_event(
        StateRecord::Dead("2"),
        "second",
        EventStream::Task("2"),
        &event,
    );
    assert!(result.is_err(), "writing over a folder gives an error");
    assert!(
        !blocked.join(".run/events").exists(),
        "no event was appended"
    );
}

/// One row of the "An attempt kept" table.
struct AttemptRow {
    /// The row's label.
    name: &'static str,
    /// The record the row keeps.
    record: StateRecord<'static>,
    /// The record's path after attempt 11.
    last_path: &'static str,
}

/// Every row of the "An attempt kept" table, in its order.
fn attempt_rows() -> [AttemptRow; 4] {
    [
        AttemptRow {
            name: "Dead",
            record: StateRecord::Dead("2"),
            last_path: ".run/dead/2.11.md",
        },
        AttemptRow {
            name: "DeadPatch",
            record: StateRecord::DeadPatch("2"),
            last_path: ".run/dead/2.11.patch",
        },
        AttemptRow {
            name: "Regressed",
            record: StateRecord::Regressed("2"),
            last_path: ".run/regressed/2.11.md",
        },
        AttemptRow {
            name: "Done",
            record: StateRecord::Done("2"),
            last_path: ".run/done/2.11",
        },
    ]
}

/// Proves kept attempts count up and keep their records beside the next one's.
///
/// Covers: rust-storage/an-attempt-kept
#[test]
fn an_attempt_kept() {
    let event = dead_event();
    for (index, row) in attempt_rows().iter().enumerate() {
        let change = scratch(&format!("attempt_kept_{index}"));
        let state = ChangeState::at(&change);
        for name in ["2.7.1.md", "22.7.md", "2.x.md", "2.+7.md"] {
            write(&change.join(".run/dead").join(name), "x");
        }
        assert_eq!(state.last_kept(row.record), 0, "{} before", row.name);
        let mut last_path = String::new();
        for attempt in [9_u64, 10, 11] {
            state
                .write(row.record, &format!("attempt {attempt}"))
                .expect("write the record");
            let kept = state
                .keep(
                    &[row.record, StateRecord::Result("2")],
                    attempt,
                    EventStream::Task("2"),
                    &event,
                )
                .expect("keep the attempt");
            assert_eq!(kept.len(), 1, "{} attempt {attempt}", row.name);
            assert!(
                change.join(&kept[0]).exists(),
                "{} attempt {attempt} kept file exists",
                row.name
            );
            assert_eq!(
                state.last_kept(row.record),
                attempt,
                "{} after {attempt}",
                row.name
            );
            last_path = kept[0].clone();
        }
        assert_eq!(last_path, row.last_path, "{} last path", row.name);
        assert!(
            !state.has(row.record),
            "{} is no longer the record",
            row.name
        );
        assert_eq!(
            state.events(EventStream::Task("2")),
            Some(format!("{}\n", event_line(&event)).repeat(3)),
            "{} events",
            row.name
        );
    }
}
