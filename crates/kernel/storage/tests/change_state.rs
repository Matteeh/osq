//! Proves the change state door: its folder, events, markers, cursors and lock.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::{AutoSteerOutcome, RejectedData};
use osq_core::{Envelope, Event, event_line};
use osq_kernel_storage::{
    ChangeState, DeliveryCursor, EventStream, Marker, PlanRunRecord, write_plan_run,
};

/// A fresh scratch folder for one test row.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("change_state")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the scratch folder");
    folder
}

/// Writes a file, creating its parent folders.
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

/// A plan run record to write through the marker door.
fn plan_run() -> PlanRunRecord {
    PlanRunRecord {
        outcome: AutoSteerOutcome::Ready,
        changed: vec![String::from("proposal.md")],
        at: String::from("2026-11-21T10:30:00.000Z"),
        pid: None,
        hash: Some(String::from("sha256:ab")),
        detail: None,
    }
}

/// Proves the change `ChangeState::new` names and the approval it reports.
///
/// Covers: rust-storage/the-change-a-state-names
#[test]
fn the_change_a_state_names() {
    let rows: [(&[&str], &str, bool); 5] = [
        (&["001-a/.run/approved"], "001-a", true),
        (&["001-a/proposal.md"], "001-a", false),
        (&["archive/001-a/.run/approved"], "archive/001-a", true),
        (
            &["001-a/proposal.md", "archive/001-a/.run/approved"],
            "001-a",
            false,
        ),
        (&[], "001-a", false),
    ];
    for (index, (files, folder, approved)) in rows.iter().enumerate() {
        let root = scratch(&format!("change_named_{index}"));
        let changes = root.join("openspec").join("changes");
        for file in *files {
            write(&changes.join(file), "x");
        }
        let state = ChangeState::new(&root, "001-a");
        assert_eq!(state, ChangeState::at(&changes.join(folder)), "row {index}");
        assert_eq!(state.is_approved(), *approved, "row {index}");
        assert_eq!(state.clone(), state, "row {index}: clone is equal");
        assert!(
            !format!("{state:?}").is_empty(),
            "row {index}: debug prints"
        );
    }
}

/// Proves each event stream appends its lines in order to its own file.
///
/// Covers: rust-storage/events-by-stream
#[test]
fn events_by_stream() {
    let rows: [(EventStream<'static>, &str); 3] = [
        (EventStream::Change, "change.jsonl"),
        (EventStream::Task("12"), "12.jsonl"),
        (EventStream::Planner, "planner.jsonl"),
    ];
    assert_eq!(EventStream::of("change"), EventStream::Change);
    assert_eq!(EventStream::of("12"), EventStream::Task("12"));
    assert_eq!(EventStream::of("planner"), EventStream::Task("planner"));
    for (index, (stream, file)) in rows.iter().enumerate() {
        let root = scratch(&format!("events_by_stream_{index}"));
        let change = root.join("openspec/changes/001-a");
        fs::create_dir_all(&change).expect("create the change folder");
        let state = ChangeState::at(&change);
        let first = rejected("first");
        let second = rejected("second");
        state
            .append_event(*stream, &first)
            .expect("append the first event");
        state
            .append_event(*stream, &second)
            .expect("append the second event");
        let path = change.join(".run/events").join(file);
        let text = fs::read_to_string(&path).expect("read the event file");
        assert_eq!(
            text,
            format!("{}\n{}\n", event_line(&first), event_line(&second)),
            "row {index}"
        );
    }
}

/// Proves a plan run marker and its event are written together.
///
/// Covers: rust-storage/marker-and-its-event
#[test]
fn marker_and_its_event() {
    let root = scratch("marker_and_event");
    let change = root.join("openspec/changes/001-a");
    fs::create_dir_all(&change).expect("create the change folder");
    let reference = scratch("marker_and_event_reference");
    let record = plan_run();
    let event = rejected("wrong idea");
    ChangeState::at(&change)
        .write_marker(Marker::PlanRun(&record), EventStream::Change, &event)
        .expect("write the marker and its event");
    write_plan_run(&reference, &record).expect("write the reference plan run");
    assert_eq!(
        fs::read(change.join(".run/plan-run.md")).expect("read the written marker"),
        fs::read(reference.join(".run/plan-run.md")).expect("read the reference marker")
    );
    let log = change.join(".run/events/change.jsonl");
    assert_eq!(
        fs::read_to_string(log).expect("read the change event file"),
        format!("{}\n", event_line(&event))
    );
}

/// Proves a marker that cannot be written appends no event.
///
/// Covers: rust-storage/marker-that-cannot-be-written
#[test]
fn marker_that_cannot_be_written() {
    let root = scratch("marker_cannot_write");
    let change = root.join("openspec/changes/001-a");
    fs::create_dir_all(change.join(".run/plan-run.md")).expect("create the marker folder");
    let record = plan_run();
    let event = rejected("wrong idea");
    let result = ChangeState::at(&change).write_marker(
        Marker::PlanRun(&record),
        EventStream::Change,
        &event,
    );
    assert!(result.is_err(), "writing over a folder fails");
    assert!(
        !change.join(".run/events").exists(),
        "no events folder is created"
    );
}

/// Proves a cursor moves and round-trips through its sorted JSON file.
///
/// Covers: rust-storage/cursor-round-trip
#[test]
fn cursor_round_trip() {
    let root = scratch("cursor_round_trip");
    let change = root.join("openspec/changes/001-a");
    fs::create_dir_all(&change).expect("create the change folder");
    let state = ChangeState::at(&change);
    let default = state.read_cursor("seen").expect("read the missing cursor");
    assert_eq!(default.position("change.jsonl"), 0);
    assert_eq!(default, DeliveryCursor::default());
    let mut cursor = default;
    cursor.move_to("change.jsonl", 12);
    cursor.move_to("1.jsonl", 3);
    cursor.move_to("change.jsonl", 20);
    assert_eq!(cursor.position("change.jsonl"), 20);
    assert_eq!(cursor.position("1.jsonl"), 3);
    assert_eq!(cursor.position("other.jsonl"), 0);
    state
        .write_cursor("seen", &cursor)
        .expect("write the cursor");
    let path = change.join(".run/delivered/seen");
    assert_eq!(
        fs::read_to_string(path).expect("read the cursor file"),
        "{\"1.jsonl\":3,\"change.jsonl\":20}\n"
    );
    assert_eq!(
        state.read_cursor("seen").expect("read the cursor again"),
        cursor
    );
}

/// Proves each malformed cursor file is refused with its relative path.
///
/// Covers: rust-storage/cursors-that-do-not-read
#[test]
fn cursors_that_do_not_read() {
    let root = scratch("cursors_bad");
    let change = root.join("openspec/changes/001-a");
    let delivered = change.join(".run/delivered");
    fs::create_dir_all(&delivered).expect("create the delivered folder");
    let rows: [(&str, Option<&str>); 4] = [
        ("list", Some("[1]\n")),
        ("negative", Some("{\"1.jsonl\":-1}\n")),
        ("word", Some("x")),
        ("folder", None),
    ];
    for (name, text) in rows {
        let path = delivered.join(name);
        match text {
            Some(text) => write(&path, text),
            None => fs::create_dir_all(&path).expect("create the folder cursor"),
        }
        let error = ChangeState::at(&change)
            .read_cursor(name)
            .expect_err("the invalid cursor is refused");
        assert_eq!(
            error.to_string(),
            format!("cursor .run/delivered/{name} is not valid"),
            "row {name}"
        );
    }
}

/// Proves only one handle holds a change lock and a holder replaces older text.
///
/// Covers: rust-storage/one-holder-at-a-time
#[test]
fn one_holder_at_a_time() {
    let root = scratch("one_holder");
    let change = root.join("openspec/changes/001-a");
    fs::create_dir_all(&change).expect("create the change folder");
    let state = ChangeState::at(&change);
    let mut first = state.open_lock().expect("open the first lock");
    assert_eq!(first.holder(), Some(String::new()));
    assert!(
        first
            .try_hold("a longer record\n")
            .expect("hold the first lock")
    );
    assert_eq!(first.holder(), Some(String::from("a longer record\n")));
    let mut second = state.open_lock().expect("open the second lock");
    assert!(!second.try_hold("b\n").expect("the second try is refused"));
    assert_eq!(second.holder(), Some(String::from("a longer record\n")));
    drop(first);
    assert!(
        second
            .try_hold("b\n")
            .expect("the second try holds after the drop")
    );
    assert_eq!(second.holder(), Some(String::from("b\n")));
    assert_eq!(
        fs::read_to_string(change.join(".run/delivery.lock")).expect("read the lock file"),
        "b\n"
    );
}

/// Proves the lock writes its ignore rules once and keeps existing bytes.
///
/// Covers: rust-storage/ignore-rules-beside-the-lock
#[test]
fn ignore_rules_beside_the_lock() {
    let root = scratch("ignore_rules");
    let change = root.join("openspec/changes/001-a");
    fs::create_dir_all(&change).expect("create the change folder");
    let state = ChangeState::at(&change);
    let lock = state.open_lock().expect("open the lock");
    drop(lock);
    let ignore = change.join(".run/.gitignore");
    assert_eq!(
        fs::read_to_string(&ignore).expect("read the ignore file"),
        "/.gitignore\n/delivery.lock\n/delivered/\n.*.tmp\n"
    );
    fs::write(&ignore, "mine\n").expect("write the custom ignore file");
    let lock = state.open_lock().expect("open the lock again");
    drop(lock);
    assert_eq!(
        fs::read_to_string(&ignore).expect("read the ignore file again"),
        "mine\n"
    );
}

/// Proves a lock path that is a folder cannot be opened.
///
/// Covers: rust-storage/locks-that-do-not-open
#[test]
fn locks_that_do_not_open() {
    let root = scratch("lock_open_fails");
    let change = root.join("openspec/changes/001-a");
    fs::create_dir_all(change.join(".run/delivery.lock")).expect("create the lock folder");
    assert!(ChangeState::at(&change).open_lock().is_err());
    let missing = root.join("openspec/changes/002-b");
    assert!(ChangeState::at(&missing).open_lock().is_err());
    assert!(!missing.exists(), "the missing change folder stays missing");
}
