//! Proves picking the failing validator run of the archived changes.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::ValidatorOutcome;
use osq_kernel_storage::{
    ArchivedEvents, ValidatorFailing, list_changes, read_archived_events, validator_failing,
};

/// A fresh temporary project root for one row, named after the test and row.
fn temp_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("reading_validator_failing")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    root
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

/// Writes a change folder under the archive or the active changes.
fn change(root: &Path, archived: bool, folder: &str, title: &str, events: &str) {
    let dir = if archived {
        root.join("openspec/changes/archive").join(folder)
    } else {
        root.join("openspec/changes").join(folder)
    };
    write(
        &dir.join("proposal.md"),
        &format!("---\ntitle: {title}\nverify: cargo test\n---\n## Goal\n\nMoved.\n"),
    );
    write(&dir.join(".run/events/change.jsonl"), events);
}

/// Escapes one string for a JSON string literal.
fn quoted(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

/// One `validator_ran` event, with an optional output.
fn validator_ran(outcome: &str, timestamp: &str, output: Option<&str>) -> String {
    let output = output.map_or_else(String::new, |value| {
        format!(",\"output\":\"{}\"", quoted(value))
    });
    format!(
        "{{\"type\":\"validator_ran\",\"timestamp\":\"{timestamp}\",\"data\":{{\"outcome\":\"{outcome}\",\"harness\":\"claude\",\"model\":\"m\",\"duration\":1,\"exitCode\":null,\"scenarios\":1,\"findings\":[],\"restored\":[]{output}}}}}\n"
    )
}

/// Reads every change folder of a root into its archived events.
fn archived_events(root: &Path) -> Vec<ArchivedEvents> {
    read_archived_events(&list_changes(root))
}

/// One `archived` event at a timestamp.
fn archived_event(timestamp: &str) -> String {
    format!(
        "{{\"type\":\"archived\",\"timestamp\":\"{timestamp}\",\"data\":{{\"archivePath\":\"p\"}}}}\n"
    )
}

/// A failing record with the row's change, outcome, run count and error.
fn record(change: &str, outcome: ValidatorOutcome, runs: usize, error: &str) -> ValidatorFailing {
    ValidatorFailing {
        change: String::from(change),
        outcome,
        runs,
        error: String::from(error),
    }
}

/// Proves every row of "Validator failing runs".
///
/// Covers: rust-storage/validator-failing-runs
#[test]
fn validator_failing_runs() {
    let rows: [(&str, &str, &str, Option<ValidatorFailing>); 5] = [
        (
            "first",
            &validator_ran("failed", "2026-10-01T10:00:00.000Z", Some("boom")),
            "",
            Some(record("201-v", ValidatorOutcome::Failed, 1, "boom")),
        ),
        (
            "second",
            &validator_ran("failed", "2026-10-03T10:00:00.000Z", None),
            &validator_ran("unreadable", "2026-10-02T10:00:00.000Z", Some("x")),
            Some(record("201-v", ValidatorOutcome::Failed, 2, "failed")),
        ),
        (
            "third",
            &validator_ran("timed_out", "2026-10-01T10:00:00.000Z", Some("slow")),
            &validator_ran("validated", "2026-10-02T10:00:00.000Z", None),
            None,
        ),
        (
            "fourth",
            &validator_ran("validated", "2026-10-01T10:00:00.000Z", None),
            &format!(
                "{}{}",
                validator_ran(
                    "failed",
                    "2026-10-02T10:00:00.000Z",
                    Some("\n  late  \nmore")
                ),
                validator_ran("not_run", "2026-10-03T10:00:00.000Z", None)
            ),
            Some(record("202-w", ValidatorOutcome::Failed, 1, "late")),
        ),
        ("fifth", "", "", None),
    ];
    for (name, first, second, expected) in rows {
        let root = temp_root(&format!("validator_failing_runs_{name}"));
        change(&root, true, "201-v", "V", first);
        change(&root, true, "202-w", "W", second);
        assert_eq!(
            validator_failing(&archived_events(&root)),
            expected,
            "row {name}"
        );
    }
}

/// Proves the stable timestamp order and the count from the end.
///
/// Covers: rust-storage/validator-failing-runs
#[test]
fn validator_failing_timestamp_edges() {
    let root = temp_root("validator_failing_invalid_timestamp");
    change(
        &root,
        true,
        "301-a",
        "A",
        &validator_ran("failed", "not a time", Some("from invalid")),
    );
    change(
        &root,
        true,
        "302-b",
        "B",
        &validator_ran("failed", "1970-01-01T00:00:00.000Z", Some("from epoch")),
    );
    assert_eq!(
        validator_failing(&archived_events(&root)),
        Some(record("302-b", ValidatorOutcome::Failed, 2, "from epoch"))
    );

    let root = temp_root("validator_failing_equal_timestamps");
    change(
        &root,
        true,
        "201-v",
        "V",
        &validator_ran("validated", "2026-10-01T10:00:00.000Z", None),
    );
    change(
        &root,
        true,
        "202-w",
        "W",
        &validator_ran("failed", "2026-10-01T10:00:00.000Z", Some("equal")),
    );
    assert_eq!(
        validator_failing(&archived_events(&root)),
        Some(record("202-w", ValidatorOutcome::Failed, 1, "equal"))
    );

    let root = temp_root("validator_failing_count_stops");
    change(
        &root,
        true,
        "201-v",
        "V",
        &format!(
            "{}{}",
            validator_ran("validated", "2026-10-01T10:00:00.000Z", None),
            validator_ran("failed", "2026-10-03T10:00:00.000Z", Some("late"))
        ),
    );
    change(
        &root,
        true,
        "202-w",
        "W",
        &validator_ran("unreadable", "2026-10-02T10:00:00.000Z", Some("x")),
    );
    assert_eq!(
        validator_failing(&archived_events(&root)),
        Some(record("201-v", ValidatorOutcome::Failed, 2, "late"))
    );
}

/// Proves each failing outcome keeps the line and each other outcome clears it.
///
/// Covers: rust-storage/validator-failing-runs
#[test]
fn validator_failing_outcomes() {
    let rows: [(&str, &str, Option<ValidatorFailing>); 5] = [
        (
            "failed",
            "failed",
            Some(record("201-v", ValidatorOutcome::Failed, 1, "failed")),
        ),
        (
            "timed_out",
            "timed_out",
            Some(record("201-v", ValidatorOutcome::TimedOut, 1, "timed_out")),
        ),
        (
            "unreadable",
            "unreadable",
            Some(record(
                "201-v",
                ValidatorOutcome::Unreadable,
                1,
                "unreadable",
            )),
        ),
        ("validated", "validated", None),
        ("not_run", "not_run", None),
    ];
    for (name, outcome, expected) in rows {
        let root = temp_root(&format!("validator_failing_outcomes_{name}"));
        change(
            &root,
            true,
            "201-v",
            "V",
            &validator_ran(outcome, "2026-10-01T10:00:00.000Z", Some(" \n ")),
        );
        assert_eq!(
            validator_failing(&archived_events(&root)),
            expected,
            "row {name}"
        );
    }
}

/// Proves an active change's validator run is not read.
///
/// Covers: rust-storage/validator-failing-runs
#[test]
fn validator_failing_ignores_active() {
    let root = temp_root("validator_failing_ignores_active");
    change(
        &root,
        false,
        "201-v",
        "V",
        &validator_ran("failed", "2026-10-01T10:00:00.000Z", Some("boom")),
    );
    assert_eq!(validator_failing(&archived_events(&root)), None);
}

/// Proves every row of "Archived events of each change".
///
/// Covers: rust-storage/archived-events-of-each-change
#[test]
fn archived_events_rows() {
    const V_TIME: &str = "2026-10-01T10:00:00.000Z";
    const A1_TIME: &str = "2026-10-01T10:00:00.000Z";
    const A2_TIME: &str = "2026-10-02T10:00:00.000Z";
    let root = temp_root("archived_events_rows");
    let v = validator_ran("validated", V_TIME, None);
    let a1 = archived_event(A1_TIME);
    let a2 = archived_event(A2_TIME);
    let later = archived_event("later");
    change(&root, false, "009-open", "Open", &format!("{v}{a2}"));
    change(&root, true, "001-good", "Good", &format!("{v}{a2}"));
    change(
        &root,
        true,
        "002-broken",
        "Broken",
        &format!("{{\"type\":\"archived\"\nnot json\n\n{a1}"),
    );
    change(
        &root,
        true,
        "003-twice",
        "Twice",
        &format!("{a2}{a1}{later}"),
    );
    change(&root, true, "004-none", "None", "");
    let missing = root.join("openspec/changes/archive/004-none/.run/events/change.jsonl");
    fs::remove_file(missing).expect("remove the missing row's event file");
    change(&root, true, "005-bytes", "Bytes", "");
    let bytes = root.join("openspec/changes/archive/005-bytes/.run/events/change.jsonl");
    fs::write(bytes, [0xFF, 0xFE, b'\n']).expect("write the non-UTF-8 event file");

    let events = archived_events(&root);
    let folders: Vec<&str> = events
        .iter()
        .map(|record| record.entry.folder.as_str())
        .collect();
    assert_eq!(
        folders,
        [
            "001-good",
            "002-broken",
            "003-twice",
            "004-none",
            "005-bytes"
        ]
    );
    assert_eq!(events[0].archived_at.as_deref(), Some(A2_TIME));
    assert_eq!(events[0].validator_runs.len(), 1);
    assert_eq!(events[0].validator_runs[0].0, V_TIME);
    assert_eq!(
        events[0].validator_runs[0].1.outcome,
        ValidatorOutcome::Validated
    );
    assert_eq!(events[1].archived_at.as_deref(), Some(A1_TIME));
    assert_eq!(events[1].validator_runs, Vec::new());
    assert_eq!(events[2].archived_at.as_deref(), Some(A1_TIME));
    assert_eq!(events[2].validator_runs, Vec::new());
    assert_eq!(events[3].archived_at, None);
    assert_eq!(events[3].validator_runs, Vec::new());
    assert_eq!(events[4].archived_at, None);
    assert_eq!(events[4].validator_runs, Vec::new());
}

/// Proves validator runs keep file order and task streams are not read.
///
/// Covers: rust-storage/archived-events-of-each-change
#[test]
fn archived_events_keep_run_order_and_ignore_task_streams() {
    let root = temp_root("archived_events_run_order");
    let first = validator_ran("failed", "2026-10-02T10:00:00.000Z", Some("one"));
    let second = validator_ran("validated", "2026-10-01T10:00:00.000Z", Some("two"));
    change(&root, true, "006-runs", "Runs", &format!("{first}{second}"));
    let task = root.join("openspec/changes/archive/006-runs/.run/events/1.jsonl");
    write(
        &task,
        &validator_ran("failed", "2026-10-03T10:00:00.000Z", Some("task")),
    );
    let events = archived_events(&root);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].validator_runs.len(), 2);
    assert_eq!(events[0].validator_runs[0].0, "2026-10-02T10:00:00.000Z");
    assert_eq!(events[0].validator_runs[1].0, "2026-10-01T10:00:00.000Z");
}
