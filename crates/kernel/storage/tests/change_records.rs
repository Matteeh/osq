//! Proves the change records and event streams `ChangeState` answers by name.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{ChangeState, EventStream, StateRecord};

/// A fresh scratch folder for one test row.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("change_records")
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

/// One row of the "Change records" table.
struct RecordRow {
    /// The row's label.
    name: &'static str,
    /// The record the row writes.
    record: StateRecord<'static>,
    /// The row's file in the change folder.
    file: &'static str,
}

/// Every row of the "Change records" table, in its order.
fn record_rows() -> Vec<RecordRow> {
    vec![
        RecordRow {
            name: "Approval",
            record: StateRecord::Approval,
            file: ".run/approved",
        },
        RecordRow {
            name: "Done",
            record: StateRecord::Done("2"),
            file: ".run/done/2",
        },
        RecordRow {
            name: "Running",
            record: StateRecord::Running("2"),
            file: ".run/running/2.pid",
        },
        RecordRow {
            name: "Dead",
            record: StateRecord::Dead("2"),
            file: ".run/dead/2.md",
        },
        RecordRow {
            name: "Regressed",
            record: StateRecord::Regressed("change"),
            file: ".run/regressed/change.md",
        },
        RecordRow {
            name: "Result",
            record: StateRecord::Result("2"),
            file: ".run/results/2.md",
        },
        RecordRow {
            name: "Rejection",
            record: StateRecord::Rejection,
            file: ".run/rejected.md",
        },
        RecordRow {
            name: "PlanLog",
            record: StateRecord::PlanLog,
            file: ".run/plan.jsonl",
        },
    ]
}

/// Proves one record at a time exists, reads unchanged, and has its path.
///
/// Covers: rust-storage/one-record-at-a-time
#[test]
fn one_record_at_a_time() {
    let rows = record_rows();
    let content = " text\n";
    for (index, row) in rows.iter().enumerate() {
        let change = scratch(&format!("one_record_{index}"));
        let state = ChangeState::at(&change);
        write(&change.join(row.file), content);
        for candidate in &rows {
            let expected = candidate.record == row.record;
            assert_eq!(
                state.has(candidate.record),
                expected,
                "{} asks {}",
                row.name,
                candidate.name
            );
            let text = if expected {
                Some(content.to_owned())
            } else {
                None
            };
            assert_eq!(
                state.read(candidate.record),
                text,
                "{} reads {}",
                row.name,
                candidate.name
            );
        }
        assert_eq!(
            row.record.path_in("a/001-b"),
            format!("a/001-b/{}", row.file),
            "{} path",
            row.name
        );
        assert_eq!(row.record.clone(), row.record, "{} clone", row.name);
        assert_eq!(row.record, row.record, "{} equality", row.name);
        assert!(
            !format!("{:?}", row.record).is_empty(),
            "{} debug",
            row.name
        );
        write_bytes(&change.join(row.file), &[0xff]);
        assert!(state.has(row.record), "{} exists with bad bytes", row.name);
        assert_eq!(state.read(row.record), None, "{} bad bytes", row.name);
    }
}

/// One row of the "Done tasks and halts" table.
struct HaltRow {
    /// The row's label.
    name: &'static str,
    /// The files under `.run/` in the row.
    files: &'static [&'static str],
    /// The done task names the row expects.
    done: &'static [&'static str],
    /// Whether the row has a halt.
    halt: bool,
}

/// Every row of the "Done tasks and halts" table, in its order.
fn halt_rows() -> [HaltRow; 5] {
    [
        HaltRow {
            name: "none",
            files: &[],
            done: &[],
            halt: false,
        },
        HaltRow {
            name: "done tasks",
            files: &["done/2", "done/10", "done/1"],
            done: &["1", "10", "2"],
            halt: false,
        },
        HaltRow {
            name: "dead patch",
            files: &["dead/1.patch"],
            done: &[],
            halt: false,
        },
        HaltRow {
            name: "dead marker",
            files: &["dead/1.md"],
            done: &[],
            halt: true,
        },
        HaltRow {
            name: "regressed marker",
            files: &["regressed/change.md"],
            done: &[],
            halt: true,
        },
    ]
}

/// Proves the done task names and the halt a change's folders give.
///
/// Covers: rust-storage/done-tasks-and-halts
#[test]
fn done_tasks_and_halts() {
    for (index, row) in halt_rows().iter().enumerate() {
        let change = scratch(&format!("done_and_halt_{index}"));
        for file in row.files {
            write(&change.join(".run").join(file), "x");
        }
        let state = ChangeState::at(&change);
        let done: Vec<String> = row.done.iter().map(|name| (*name).to_owned()).collect();
        assert_eq!(state.done_tasks(), done, "{} done tasks", row.name);
        assert_eq!(state.has_halt(), row.halt, "{} halt", row.name);
    }
}

/// Proves the event streams and the texts a change's events folder gives.
///
/// Covers: rust-storage/event-streams-of-a-change
#[test]
fn event_streams_of_a_change() {
    let change = scratch("event_streams");
    let events = change.join(".run/events");
    write(&events.join("change.jsonl"), "change text\n");
    write(&events.join("10.jsonl"), "ten\n");
    write(&events.join("2.jsonl"), "two\n");
    write_bytes(&events.join("3.jsonl"), &[0xff]);
    write(&events.join("notes.txt"), "notes\n");
    let state = ChangeState::at(&change);
    assert_eq!(
        state.event_streams(),
        vec![
            (String::from("10"), String::from("ten\n")),
            (String::from("2"), String::from("two\n")),
            (String::from("change"), String::from("change text\n")),
        ]
    );
    assert_eq!(
        state.events(EventStream::Change),
        Some(String::from("change text\n"))
    );
    assert_eq!(
        state.events(EventStream::Task("2")),
        Some(String::from("two\n"))
    );
    assert_eq!(state.events(EventStream::Task("3")), None);
    assert_eq!(state.events(EventStream::Planner), None);
    let missing = scratch("event_streams_missing");
    let missing_state = ChangeState::at(&missing);
    assert_eq!(
        missing_state.event_streams(),
        Vec::<(String, String)>::new()
    );
    assert_eq!(missing_state.events(EventStream::Change), None);
}
