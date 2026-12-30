//! Proves the change-document facts storage reads from one change folder.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{
    PauseRecord, Rejection, RunningLock, read_measured_ms, read_planner, read_rejection,
    read_running_lock, timestamp_ms, timestamp_text,
};

/// A fresh scratch change folder under `CARGO_TARGET_TMPDIR`.
fn scratch(test: &str, name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("reading_document_facts")
        .join(test)
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the scratch change folder is created");
    folder
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent")).expect("the parent is made");
    fs::write(path, text).expect("the file is written");
}

/// A brief whose frontmatter planner is the table's spaced `claude`.
const BRIEF: &str = "---\nplanner: \" claude \"\n---\n";

/// The rejection marker `M` of the table: ` By hand ` at 10:00.
const MARKER: &str = "---\nreason: \" By hand \"\ntimestamp: 2026-10-06T10:00:00.000Z\n---\n";

/// One row of the "Planner of a change" table.
struct PlannerRow {
    /// The scratch folder's name.
    name: &'static str,
    /// The brief to write, or no brief file.
    brief: Option<&'static str>,
    /// The manifest to write, or no manifest file.
    manifest: Option<&'static str>,
    /// The planner the row expects.
    expected: Option<&'static str>,
}

/// One row of the "Rejection of a change" table.
struct RejectionRow {
    /// The scratch folder's name.
    name: &'static str,
    /// The `change.jsonl` lines, in order; empty for no event file.
    lines: &'static [&'static str],
    /// The marker to write, or no marker file.
    marker: Option<&'static str>,
    /// The reason and timestamp the row expects.
    expected: Option<(&'static str, &'static str)>,
}

/// Writes the row's brief and manifest and checks its planner.
fn assert_planner_row(test: &str, row: &PlannerRow) {
    let folder = scratch(test, row.name);
    if let Some(brief) = row.brief {
        write(&folder.join("brief.md"), brief);
    }
    if let Some(manifest) = row.manifest {
        write(&folder.join(".run/manifest.json"), manifest);
    }
    assert_eq!(
        read_planner(&folder).as_deref(),
        row.expected,
        "{}",
        row.name
    );
}

/// Writes the row's rejection records and checks its rejection.
fn assert_rejection_row(test: &str, row: &RejectionRow) {
    let folder = scratch(test, row.name);
    if !row.lines.is_empty() {
        write(
            &folder.join(".run/events/change.jsonl"),
            &format!("{}\n", row.lines.join("\n")),
        );
    }
    if let Some(marker) = row.marker {
        write(&folder.join(".run/rejected.md"), marker);
    }
    let expected = row.expected.map(|(reason, timestamp)| Rejection {
        reason: String::from(reason),
        timestamp: String::from(timestamp),
    });
    assert_eq!(read_rejection(&folder), expected, "{}", row.name);
}

/// Proves every row of the "Planner of a change" table.
///
/// Covers: rust-storage/planner-of-a-change
#[test]
fn planner_of_a_change() {
    let rows = [
        PlannerRow {
            name: "manifest-planner",
            brief: Some(BRIEF),
            manifest: Some(r#"{"planner":" codex "}"#),
            expected: Some("codex"),
        },
        PlannerRow {
            name: "blank-manifest-planner",
            brief: Some(BRIEF),
            manifest: Some(r#"{"planner":"  "}"#),
            expected: Some("claude"),
        },
        PlannerRow {
            name: "broken-manifest",
            brief: Some(BRIEF),
            manifest: Some(r#"{"planner""#),
            expected: Some("claude"),
        },
        PlannerRow {
            name: "no-manifest",
            brief: Some(BRIEF),
            manifest: None,
            expected: Some("claude"),
        },
        PlannerRow {
            name: "no-brief-frontmatter",
            brief: Some("# Brief\n"),
            manifest: None,
            expected: None,
        },
        PlannerRow {
            name: "no-files",
            brief: None,
            manifest: None,
            expected: None,
        },
    ];
    for row in &rows {
        assert_planner_row("planner_of_a_change", row);
    }
}

/// Proves odd planner records fall back or read as absent.
///
/// Covers: rust-storage/planner-of-a-change
#[test]
fn planner_edges() {
    let rows = [
        PlannerRow {
            name: "numeric-manifest",
            brief: Some(BRIEF),
            manifest: Some(r#"{"planner":7}"#),
            expected: Some("claude"),
        },
        PlannerRow {
            name: "null-manifest",
            brief: Some(BRIEF),
            manifest: Some(r#"{"planner":null}"#),
            expected: Some("claude"),
        },
        PlannerRow {
            name: "array-manifest",
            brief: Some(BRIEF),
            manifest: Some(r#"["planner"]"#),
            expected: Some("claude"),
        },
        PlannerRow {
            name: "numeric-brief",
            brief: Some("---\nplanner: 7\n---\n"),
            manifest: None,
            expected: None,
        },
    ];
    for row in &rows {
        assert_planner_row("planner_edges", row);
    }
}

/// Proves every row of the "Rejection of a change" table.
///
/// Covers: rust-storage/rejection-of-a-change
#[test]
fn rejection_of_a_change() {
    let rows = [
        RejectionRow {
            name: "first-valid-event",
            lines: &[
                "not json",
                r#"{"type":"approved","timestamp":"2026-10-06T08:00:00.000Z","data":{"reason":"ignored"}}"#,
                r#"{"type":"rejected","timestamp":"2026-10-06T08:30:00.000Z","data":{"reason":"   "}}"#,
                r#"{"type":"rejected","timestamp":"2026-10-06T09:00:00.000Z","data":{"reason":" Too big "}}"#,
            ],
            marker: Some(MARKER),
            expected: Some(("Too big", "2026-10-06T09:00:00.000Z")),
        },
        RejectionRow {
            name: "bad-event-timestamp",
            lines: &[r#"{"type":"rejected","timestamp":"soon","data":{"reason":"Too big"}}"#],
            marker: Some(MARKER),
            expected: Some(("By hand", "2026-10-06T10:00:00.000Z")),
        },
        RejectionRow {
            name: "marker-only",
            lines: &[],
            marker: Some(MARKER),
            expected: Some(("By hand", "2026-10-06T10:00:00.000Z")),
        },
        RejectionRow {
            name: "marker-without-reason",
            lines: &[],
            marker: Some("---\ntimestamp: 2026-10-06T10:00:00.000Z\n---\n"),
            expected: None,
        },
        RejectionRow {
            name: "no-records",
            lines: &[],
            marker: None,
            expected: None,
        },
    ];
    for row in &rows {
        assert_rejection_row("rejection_of_a_change", row);
    }
}

/// Proves odd rejection records fall back or read as absent.
///
/// Covers: rust-storage/rejection-of-a-change
#[test]
fn rejection_edges() {
    let rows = [
        RejectionRow {
            name: "bad-marker-time",
            lines: &[],
            marker: Some("---\nreason: \" By hand \"\ntimestamp: soon\n---\n"),
            expected: None,
        },
        RejectionRow {
            name: "blank-marker-reason",
            lines: &[],
            marker: Some("---\nreason: \"  \"\ntimestamp: 2026-10-06T10:00:00.000Z\n---\n"),
            expected: None,
        },
        RejectionRow {
            name: "event-without-reason",
            lines: &[r#"{"type":"rejected","timestamp":"2026-10-06T09:00:00.000Z","data":{}}"#],
            marker: Some(MARKER),
            expected: Some(("By hand", "2026-10-06T10:00:00.000Z")),
        },
        RejectionRow {
            name: "event-without-time",
            lines: &[r#"{"type":"rejected","data":{"reason":"x"}}"#],
            marker: Some(MARKER),
            expected: Some(("By hand", "2026-10-06T10:00:00.000Z")),
        },
        RejectionRow {
            name: "unparsable-marker",
            lines: &[],
            marker: Some("---\nreason: [\n---\n"),
            expected: None,
        },
    ];
    for row in &rows {
        assert_rejection_row("rejection_edges", row);
    }
}

/// Proves the lock and measured milliseconds of tasks 1, 2 and 3.
///
/// Covers: rust-storage/lock-and-measured-time-of-a-task
#[test]
fn lock_and_measured_time_of_a_task() {
    let folder = scratch("lock_and_measured_time_of_a_task", "change");
    let lines = [
        "not json",
        r#"{"type":"mystery","timestamp":"2025-10-02T08:00:00.000Z","data":{}}"#,
        r#"{"type":"measures","timestamp":"2025-10-02T09:00:00.000Z","data":{"phase":"start"}}"#,
        r#"{"type":"measures","timestamp":"2025-10-02T09:00:01.250Z","data":{"phase":"end"}}"#,
        r#"{"type":"measures","timestamp":"2025-10-02T09:01:00.000Z","data":{"phase":"start"}}"#,
        r#"{"type":"measures","timestamp":"2025-10-02T09:01:02.000Z","data":{"phase":"end"}}"#,
        r#"{"type":"measures","timestamp":"2025-10-02T09:02:00.000Z","data":{"phase":"start"}}"#,
    ];
    write(
        &folder.join(".run/events/1.jsonl"),
        &format!("{}\n", lines.join("\n")),
    );
    write(
        &folder.join(".run/running/1.pid"),
        r#"{"pid":4242,"startedAt":1759395600000}"#,
    );
    write(
        &folder.join(".run/events/2.jsonl"),
        r#"{"type":"started","timestamp":"2025-10-02T09:00:00.000Z","data":{}}"#,
    );
    write(&folder.join(".run/running/2.pid"), "4242");
    assert_eq!(
        read_running_lock(&folder, "1"),
        Some(RunningLock {
            pid: 4242,
            started_at_ms: 1_759_395_600_000,
        })
    );
    assert_eq!(read_measured_ms(&folder, "1"), Some(3250));
    assert_eq!(read_running_lock(&folder, "2"), None);
    assert_eq!(read_measured_ms(&folder, "2"), None);
    assert_eq!(read_running_lock(&folder, "3"), None);
    assert_eq!(read_measured_ms(&folder, "3"), None);
}

/// Proves the table's timestamps and every day from 1601 through 2200.
///
/// Covers: rust-storage/timestamps-written-and-read
#[test]
fn timestamps_written_and_read() {
    let rows: [(i64, &str); 5] = [
        (0, "1970-01-01T00:00:00.000Z"),
        (-1, "1969-12-31T23:59:59.999Z"),
        (951_827_696_789, "2000-02-29T12:34:56.789Z"),
        (1_759_395_600_000, "2025-10-02T09:00:00.000Z"),
        (4_922_899_200_000, "2126-01-01T00:00:00.000Z"),
    ];
    for (ms, text) in rows {
        assert_eq!(timestamp_text(ms), text, "{ms}");
        assert_eq!(timestamp_ms(text), Some(ms), "{text}");
    }
    let mut ms = timestamp_ms("1601-01-01T00:00:00.000Z").expect("the first day reads");
    let end = timestamp_ms("2201-01-01T00:00:00.000Z").expect("the day after reads");
    while ms < end {
        let text = timestamp_text(ms);
        assert_eq!(timestamp_ms(&text), Some(ms), "{text}");
        ms += 86_400_000;
    }
}

/// A pause record whose `until` is the given text.
fn pause(until: &str) -> PauseRecord {
    PauseRecord {
        task: String::from("1"),
        until: String::from(until),
        source: String::from("wait"),
        error: None,
    }
}

/// Proves the pause's end before, at and after its time.
///
/// Covers: rust-storage/pause-before-at-and-after-its-end
#[test]
fn pause_before_at_and_after_its_end() {
    let current = pause("2025-10-02T09:00:00.000Z");
    let end = 1_759_395_600_000;
    assert_eq!(current.ends_after(end - 1), Some(end));
    assert_eq!(current.ends_after(end), None);
    assert_eq!(current.ends_after(end + 1), None);
    assert_eq!(pause("soon").ends_after(0), None);
}
