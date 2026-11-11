//! Proves the archive feature's reaction to finishing events.

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use osq_core::event::{
    DeadData, DeadReason, DoneData, DoneManualData, FailureReason, RejectedData, RetryData,
};
use osq_core::{Envelope, Event, EventKind, Feature, FeatureError, Output, Reaction, event_line};
use osq_feature_archive::ArchiveFeature;

use support::{run, scratch, tree};

/// The fixture change folder relative to a project root.
const CHANGE: &str = "openspec/changes/007-sample";

/// The archived folder relative to a project root.
const ARCHIVED: &str = "openspec/changes/archive/007-sample";

/// The fixed time every test event carries.
const AT: &str = "2026-10-21T08:10:00.000Z";

/// Proves the feature reacts to the three finishing event kinds in order.
///
/// Covers: rust-archive/archive-reacts-to-done-events
#[test]
fn archive_reacts_to_done_events() {
    assert_eq!(
        ArchiveFeature.reacts_to(),
        vec![EventKind::Done, EventKind::DoneManual, EventKind::Retry]
    );
}

/// Proves each finishing event archives a change whose tasks are all done.
///
/// Covers: rust-archive/last-done-archives-the-change
#[test]
fn last_done_archives_the_change() {
    let rows = [
        ("done", done("2", AT)),
        ("done-manual", done_manual("2", AT)),
        ("retry", retry("change", AT)),
    ];
    for (name, envelope) in rows {
        let root = scratch(&format!("reaction-archives-{name}"));
        let expected = scratch(&format!("reaction-archives-expected-{name}"));
        let change = root.join(CHANGE);

        let output = react(&root, &change, &envelope).expect("the change archives");

        assert_eq!(output.text, "", "{name}");
        assert!(!change.exists(), "{name}: the change folder is gone");
        run(&expected, &["007"]).expect("the archive command archives");
        assert_eq!(
            without_timed(tree(&root)),
            without_timed(tree(&expected)),
            "{name}: the reaction archives as the command does"
        );
    }
}

/// Proves an open task and an event of another kind leave every file alone.
///
/// Covers: rust-archive/open-task-and-other-events
#[test]
fn open_task_and_other_events() {
    let rows: [(&str, Option<&str>, Envelope); 4] = [
        ("open-done", Some(".run/done/2"), done("1", AT)),
        ("open-retry", Some(".run/done/1"), retry("1", AT)),
        ("dead", None, dead("2", AT)),
        ("rejected", None, rejected()),
    ];
    for (name, removed, envelope) in rows {
        let root = scratch(&format!("reaction-open-{name}"));
        let change = root.join(CHANGE);
        if let Some(removed) = removed {
            fs::remove_file(change.join(removed)).expect("the done marker is removed");
        }
        let before = tree(&root);

        let output = react(&root, &change, &envelope).expect("the event is passed over");

        assert_eq!(output.text, "", "{name}");
        assert_eq!(tree(&root), before, "{name}: every file is as it was");
    }
}

/// Proves a failed archive is reported once per event and remembered.
///
/// Covers: rust-archive/failed-archive-is-reported-once-per-event
#[test]
fn failed_archive_is_reported_once_per_event() {
    let root = scratch("reaction-failed-once");
    let change = root.join(CHANGE);
    append(&change.join("proposal.md"), "More.");
    let a = done("2", AT);
    let b = done("2", "2026-10-21T09:10:00.000Z");

    let error = react(&root, &change, &a).expect_err("the first try fails");
    assert_eq!(
        error.to_string(),
        "archive failed: 007-sample changed since it was approved"
    );
    assert_eq!(read(&change.join(".run/archive-tried")), line(&a));
    let after_first = tree(&root);

    let output = react(&root, &change, &a).expect("the remembered event is passed over");
    assert_eq!(output.text, "");
    assert_eq!(tree(&root), after_first, "the second try writes nothing");

    let error = react(&root, &change, &b).expect_err("the later event tries again");
    assert_eq!(
        error.to_string(),
        "archive failed: 007-sample changed since it was approved"
    );
    assert_eq!(read(&change.join(".run/archive-tried")), line(&b));
    assert!(change.is_dir(), "the change folder stays");
    assert!(!root.join("openspec/changes/archive").exists());
}

/// Proves a not-done change records a finishing event but not a retry.
///
/// A retry on a change whose done markers have no done events cannot archive,
/// and the marker state already says why, so the retry leaves no record.
///
/// Covers: rust-archive/failed-archive-is-reported-once-per-event
#[test]
fn not_done_records_only_a_finishing_event() {
    let rows = [
        ("done", done("2", AT), true),
        ("retry", retry("change", AT), false),
    ];
    for (name, envelope, recorded) in rows {
        let root = scratch(&format!("reaction-not-done-{name}"));
        let change = root.join(CHANGE);
        fs::remove_file(change.join(".run/events/2.jsonl"))
            .expect("the second task's done event is removed");

        let error = react(&root, &change, &envelope).expect_err("the change is not done");

        assert_eq!(error.to_string(), "archive failed: 007-sample is not done");
        assert_eq!(
            change.join(".run/archive-tried").exists(),
            recorded,
            "{name}: the record follows the event's kind"
        );
    }
}

/// Proves a red verify leaves what the archive records and is tried once.
///
/// Covers: rust-archive/red-verify-is-recorded-as-archive-records-it
#[test]
fn red_verify_is_recorded_as_archive_records_it() {
    let root = scratch("reaction-red-verify");
    let change = root.join(CHANGE);
    fs::write(root.join("verify.cjs"), "process.exit(1);\n").expect("the verifier is made red");
    let envelope = done("2", AT);

    let error = react(&root, &change, &envelope).expect_err("the red verify stops the archive");
    assert_eq!(
        error.to_string(),
        "archive failed: 007-sample: verify of task 1 failed"
    );
    assert_eq!(
        read(&change.join(".run/regressed/1.md")),
        "---\nreason: verify_red\ncommand: \"node verify.cjs\"\nexit_code: 1\n---\nArchive-time task 1 verification failed.\n(no output)\nFull output: .run/logs/1-1.log\n"
    );
    assert_eq!(read(&change.join(".run/archive-tried")), line(&envelope));
    let after_first = tree(&root);

    let output = react(&root, &change, &envelope).expect("the remembered event is passed over");
    assert_eq!(output.text, "");
    assert_eq!(tree(&root), after_first, "the second try writes nothing");
}

/// Proves a successful try removes the record an earlier try left.
///
/// Covers: rust-archive/successful-try-leaves-no-record
#[test]
fn successful_try_leaves_no_record() {
    let root = scratch("reaction-success-record");
    let change = root.join(CHANGE);
    fs::write(change.join(".run/archive-tried"), "earlier\n").expect("the record is written");

    let output = react(&root, &change, &done("2", AT)).expect("the change archives");

    assert_eq!(output.text, "");
    assert!(root.join(ARCHIVED).is_dir(), "the change archives");
    assert!(
        !root.join(ARCHIVED).join(".run/archive-tried").exists(),
        "the archived folder holds no record"
    );
}

/// Runs the archive feature's reaction for one change and event.
fn react(root: &Path, change: &Path, envelope: &Envelope) -> Result<Output, FeatureError> {
    ArchiveFeature.react(&Reaction::new(root, change, envelope))
}

/// Builds a `done` event for one task.
fn done(task: &str, at: &str) -> Envelope {
    Envelope {
        timestamp: at.to_owned(),
        event: Event::Done(DoneData {
            task: task.to_owned(),
        }),
    }
}

/// Builds a `done_manual` event for one task.
fn done_manual(task: &str, at: &str) -> Envelope {
    Envelope {
        timestamp: at.to_owned(),
        event: Event::DoneManual(DoneManualData {
            task: task.to_owned(),
            reason: "the human marked it done".to_owned(),
        }),
    }
}

/// Builds a `retry` event for one target.
fn retry(target: &str, at: &str) -> Envelope {
    Envelope {
        timestamp: at.to_owned(),
        event: Event::Retry(RetryData {
            target: target.to_owned(),
            reason: FailureReason::VerifyRed,
            attempt: 1,
            automatic: None,
        }),
    }
}

/// Builds a `dead` event for one task.
fn dead(task: &str, at: &str) -> Envelope {
    Envelope {
        timestamp: at.to_owned(),
        event: Event::Dead(DeadData {
            task: task.to_owned(),
            reason: DeadReason::NoResult,
        }),
    }
}

/// Builds a `rejected` event.
fn rejected() -> Envelope {
    Envelope {
        timestamp: AT.to_owned(),
        event: Event::Rejected(RejectedData {
            reason: "no".to_owned(),
        }),
    }
}

/// The record text one event leaves: its line and a line break.
fn line(envelope: &Envelope) -> String {
    format!("{}\n", event_line(envelope))
}

/// Appends text to one file.
fn append(path: &Path, text: &str) {
    let mut current = read(path);
    current.push_str(text);
    fs::write(path, current).expect("the file is written");
}

/// Reads one file as UTF-8 text.
fn read(path: &Path) -> String {
    fs::read_to_string(path).expect("the file reads")
}

/// A tree without the files whose bytes hold times.
fn without_timed(entries: BTreeMap<String, Option<Vec<u8>>>) -> BTreeMap<String, Option<Vec<u8>>> {
    entries
        .into_iter()
        .filter(|(path, _)| !is_timed(path))
        .collect()
}

/// Whether one project-relative path lies in `.run/logs` or `.run/events`.
fn is_timed(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts
        .windows(2)
        .any(|pair| pair[0] == ".run" && matches!(pair[1], "logs" | "events"))
}
