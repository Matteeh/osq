//! Proves copying a change's records and streams puts them back as they were.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::Envelope;
use osq_core::Event;
use osq_core::event::RejectedData;
use osq_kernel_storage::{ChangeState, EventStream, StateRecord};

/// A fresh scratch folder for one test row.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("state_copies")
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

/// A `rejected` event envelope whose reason is `reason`.
fn rejected(reason: &str) -> Envelope {
    Envelope {
        timestamp: String::from("2026-10-17T10:00:00.000Z"),
        event: Event::Rejected(RejectedData {
            reason: String::from(reason),
        }),
    }
}

/// Proves a copy of records and a stream puts each one back as it was.
///
/// Covers: rust-storage/records-put-back
#[test]
fn records_put_back() {
    let rows: [(Option<&str>, Option<&str>); 2] =
        [(Some("old halt\n"), Some("first event\n")), (None, None)];
    for (index, (halt_text, event_text)) in rows.into_iter().enumerate() {
        let change = scratch(&format!("put_back_{index}"));
        let state = ChangeState::at(&change);
        if let Some(text) = halt_text {
            write(&change.join(".run/regressed/change.md"), text);
        }
        if let Some(text) = event_text {
            write(&change.join(".run/events/change.jsonl"), text);
        }
        let records = [
            StateRecord::Regressed("change"),
            StateRecord::Regressed("change.1"),
        ];
        let streams = [EventStream::Change];
        let copy = state.copy(&records, &streams);
        assert_eq!(copy.clone(), copy, "row {index} clone");
        assert!(!format!("{copy:?}").is_empty(), "row {index} debug");
        state
            .write(StateRecord::Regressed("change"), "new halt\n")
            .expect("write another halt");
        state
            .keep(
                &[StateRecord::Regressed("change")],
                1,
                EventStream::Change,
                &rejected("retry"),
            )
            .expect("keep the halt as attempt 1 with an event");
        state.put_back(&copy);
        assert_eq!(
            state.read(StateRecord::Regressed("change")),
            halt_text.map(str::to_owned),
            "row {index} halt"
        );
        assert_eq!(
            state.read(StateRecord::Regressed("change.1")),
            None,
            "row {index} kept halt"
        );
        assert_eq!(
            state.events(EventStream::Change),
            event_text.map(str::to_owned),
            "row {index} stream"
        );
        assert_eq!(
            state.last_kept(StateRecord::Regressed("change")),
            0,
            "row {index} last kept"
        );
        assert_eq!(state.copy(&records, &streams), copy, "row {index} new copy");
    }

    let change = scratch("put_back_missing_folder");
    let state = ChangeState::at(&change);
    state
        .write(StateRecord::Rejection, "no\n")
        .expect("write a rejection");
    let copy = state.copy(&[StateRecord::Rejection], &[]);
    fs::remove_dir_all(change.join(".run")).expect("remove the run folder");
    state.put_back(&copy);
    assert_eq!(
        state.read(StateRecord::Rejection),
        Some(String::from("no\n")),
        "the record's folder is created again"
    );
}
