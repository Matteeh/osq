//! Proves the change records and event streams `ChangeState` answers by name.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use osq_kernel_storage::{
    ChangeState, EventStream, StateRecord, is_state_path, remove_autopilot_stop,
};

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

/// One row of the "Change records" table.
fn row(name: &'static str, record: StateRecord<'static>, file: &'static str) -> RecordRow {
    RecordRow { name, record, file }
}

/// Every row of the "Change records" table, in its order.
fn record_rows() -> Vec<RecordRow> {
    vec![
        row("Approval", StateRecord::Approval, ".run/approved"),
        row("Done", StateRecord::Done("2"), ".run/done/2"),
        row("Running", StateRecord::Running("2"), ".run/running/2.pid"),
        row("Dead", StateRecord::Dead("2"), ".run/dead/2.md"),
        row(
            "DeadPatch",
            StateRecord::DeadPatch("2"),
            ".run/dead/2.patch",
        ),
        row(
            "Regressed",
            StateRecord::Regressed("change"),
            ".run/regressed/change.md",
        ),
        row("Result", StateRecord::Result("2"), ".run/results/2.md"),
        row("Rejection", StateRecord::Rejection, ".run/rejected.md"),
        row("PlanLog", StateRecord::PlanLog, ".run/plan.jsonl"),
        row("PlanRun", StateRecord::PlanRun, ".run/plan-run.md"),
        row("Base", StateRecord::Base, ".run/base"),
        row(
            "RequirementsBase",
            StateRecord::RequirementsBase,
            ".run/requirements-base",
        ),
        row("StackedOn", StateRecord::StackedOn, ".run/stacked-on"),
        row("Pause", StateRecord::Pause, ".run/paused.md"),
        row("Manifest", StateRecord::Manifest, ".run/manifest.json"),
        row("Approver", StateRecord::Approver, ".run/approver"),
        row(
            "ArchiveTried",
            StateRecord::ArchiveTried,
            ".run/archive-tried",
        ),
        row(
            "ArchivedSpecs",
            StateRecord::ArchivedSpecs,
            ".run/archive-specs.json",
        ),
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
        assert_eq!(row.record.path(), row.file, "{} path", row.name);
        assert_eq!(
            row.record.path_in("a/001-b"),
            format!("a/001-b/{}", row.file),
            "{} path_in",
            row.name
        );
        assert_eq!(
            StateRecord::at(row.file),
            Some(row.record),
            "{} at",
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
        fs::remove_file(change.join(row.file)).expect("remove the bad file");
        fs::create_dir_all(change.join(row.file)).expect("put a folder at the record path");
        assert!(
            !state.has(row.record),
            "{} is a folder, not a record",
            row.name
        );
        assert_eq!(state.read(row.record), None, "{} folder read", row.name);
    }
}

/// Proves removing a record takes it away and removing it again is an error.
///
/// Covers: rust-storage/a-removed-record
#[test]
fn a_removed_record() {
    let change = scratch("a_removed_record");
    let state = ChangeState::at(&change);
    state
        .write(StateRecord::ArchiveTried, "tried\n")
        .expect("write the archive-tried record");
    state
        .write(StateRecord::Base, "base\n")
        .expect("write the base record");
    state
        .remove(StateRecord::ArchiveTried)
        .expect("remove the archive-tried record");
    assert!(
        !state.has(StateRecord::ArchiveTried),
        "ArchiveTried is gone"
    );
    assert!(state.has(StateRecord::Base), "Base is still there");
    assert!(
        state.remove(StateRecord::ArchiveTried).is_err(),
        "removing a missing record is an error"
    );
}

/// Proves files that are not records, and when a record was written.
///
/// Covers: rust-storage/files-that-are-no-record
#[test]
fn files_that_are_no_record() {
    let paths = [
        "approved",
        ".run/other",
        ".run/dead/2.txt",
        ".run/running/2.json",
        ".run/events/2.jsonl",
    ];
    for path in paths {
        assert_eq!(StateRecord::at(path), None, "at({path:?})");
    }
    let change = scratch("files_that_are_no_record");
    let state = ChangeState::at(&change);
    write(&change.join(".run/results/2.md"), "text\n");
    let written = state
        .written_at(StateRecord::Result("2"))
        .expect("the written result has a time");
    let age = SystemTime::now()
        .duration_since(written)
        .expect("the write time is not in the future");
    assert!(age < Duration::from_secs(60), "written {age:?} ago");
    assert_eq!(state.written_at(StateRecord::Result("3")), None);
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

/// One row of the "State paths of a change" table.
struct StatePathRow {
    /// The row's path.
    path: &'static str,
    /// Whether the path is osq state.
    state: bool,
}

/// Every row of the "State paths of a change" table, in its order.
fn state_path_rows() -> [StatePathRow; 7] {
    [
        StatePathRow {
            path: ".run",
            state: true,
        },
        StatePathRow {
            path: ".run/approved",
            state: true,
        },
        StatePathRow {
            path: ".run/events/1.jsonl",
            state: true,
        },
        StatePathRow {
            path: "proposal.md",
            state: false,
        },
        StatePathRow {
            path: "adr/.run/notes.md",
            state: false,
        },
        StatePathRow {
            path: ".running",
            state: false,
        },
        StatePathRow {
            path: "",
            state: false,
        },
    ]
}

/// Proves which paths of a change folder are osq state.
///
/// Covers: rust-storage/state-paths-of-a-change
#[test]
fn state_paths_of_a_change() {
    for row in state_path_rows() {
        assert_eq!(
            is_state_path(row.path),
            row.state,
            "is_state_path({:?})",
            row.path
        );
    }
}

/// Proves removing an autopilot stop ignores a missing file and reports other errors.
///
/// Covers: rust-storage/a-removed-autopilot-stop
#[test]
fn a_removed_autopilot_stop() {
    let root = scratch("remove_autopilot_stop");
    let stop = root.join("openspec").join(".run").join("autopilot-stop.md");
    write(&stop, "---\nreason: halted\n---\n");
    remove_autopilot_stop(&root).expect("remove the stop");
    assert!(!stop.exists(), "the stop is gone");
    remove_autopilot_stop(&root).expect("removing a missing stop is no error");
    fs::create_dir_all(&stop).expect("put a folder in the stop's place");
    assert!(
        remove_autopilot_stop(&root).is_err(),
        "removing a folder at the stop's path gives an error"
    );
}

/// Proves where each event stream lives in a change folder.
///
/// Covers: rust-storage/where-a-stream-is
#[test]
fn where_a_stream_is() {
    let rows = [
        (EventStream::Change, "change.jsonl"),
        (EventStream::Task("2"), "2.jsonl"),
        (EventStream::Planner, "planner.jsonl"),
    ];
    for (stream, file) in rows {
        assert_eq!(
            stream.path_in("a/001-b"),
            format!("a/001-b/.run/events/{file}")
        );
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
