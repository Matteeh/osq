//! Proves autopilot's marker and stop bytes match TypeScript's fixtures and
//! that markers which do not read give none.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{
    AutopilotMarker, AutopilotStop, read_autopilot_marker, read_autopilot_stop,
    write_autopilot_marker, write_autopilot_stop,
};

/// The creation and stop time every fixture row uses.
const CREATED_AT: &str = "2026-11-29T10:00:00.000Z";

/// The queue approval hash of the three full marker rows.
const QUEUE_APPROVAL: &str =
    "sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc";

/// A fresh temporary folder for one row, with nothing left at its name.
fn temp_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("autopilot_records")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    folder
}

/// Builds a marker with the row's values.
fn marker(
    item: &str,
    queue_approval: &str,
    created_at: &str,
    planner_started_at: Option<&str>,
    approved_at: Option<&str>,
) -> AutopilotMarker {
    AutopilotMarker {
        item: String::from(item),
        queue_approval: String::from(queue_approval),
        created_at: String::from(created_at),
        planner_started_at: planner_started_at.map(String::from),
        approved_at: approved_at.map(String::from),
    }
}

/// One row of "Autopilot markers match TypeScript".
struct MarkerRow {
    /// The fixture file's name.
    file: &'static str,
    /// The fixture's bytes, printed by TypeScript's `writeAutopilotMarker`.
    fixture: &'static str,
    /// The marker written and read back.
    marker: AutopilotMarker,
}

/// The five rows of "Autopilot markers match TypeScript".
fn marker_rows() -> Vec<MarkerRow> {
    vec![
        MarkerRow {
            file: "marker-created.md",
            fixture: include_str!("fixtures/autopilot/marker-created.md"),
            marker: marker("rust-autopilot", QUEUE_APPROVAL, CREATED_AT, None, None),
        },
        MarkerRow {
            file: "marker-started.md",
            fixture: include_str!("fixtures/autopilot/marker-started.md"),
            marker: marker(
                "rust-autopilot",
                QUEUE_APPROVAL,
                CREATED_AT,
                Some("2026-11-29T10:00:05.000Z"),
                None,
            ),
        },
        MarkerRow {
            file: "marker-approved.md",
            fixture: include_str!("fixtures/autopilot/marker-approved.md"),
            marker: marker(
                "rust-autopilot",
                QUEUE_APPROVAL,
                CREATED_AT,
                Some("2026-11-29T10:00:05.000Z"),
                Some("2026-11-29T11:00:00.000Z"),
            ),
        },
        MarkerRow {
            file: "marker-numeric.md",
            fixture: include_str!("fixtures/autopilot/marker-numeric.md"),
            marker: marker("123", "sha256:1", CREATED_AT, None, None),
        },
        MarkerRow {
            file: "marker-null.md",
            fixture: include_str!("fixtures/autopilot/marker-null.md"),
            marker: marker("null", "sha256:1", CREATED_AT, None, None),
        },
    ]
}

/// Proves "Autopilot markers match TypeScript".
///
/// Covers: rust-storage/autopilot-markers-match-typescript
#[test]
fn autopilot_markers_match_typescript() {
    for row in marker_rows() {
        let folder = temp_folder(row.file);
        write_autopilot_marker(&folder, &row.marker).expect("write the marker");
        let path = folder.join(".run").join("autopilot.md");
        let bytes = fs::read_to_string(&path).expect("read the marker");
        assert_eq!(bytes, row.fixture, "row {}", row.file);
        assert_eq!(
            read_autopilot_marker(&folder),
            Some(row.marker),
            "row {}",
            row.file
        );
    }
}

/// Proves "Autopilot markers that do not read".
///
/// Covers: rust-storage/autopilot-markers-that-do-not-read
#[test]
fn autopilot_markers_that_do_not_read() {
    let rows: [(&str, Option<&str>, Option<AutopilotMarker>); 5] = [
        ("no_file", None, None),
        (
            "no_queue_approval",
            Some("---\nitem: a\ncreated_at: 2026-11-29T10:00:00.000Z\n---\n"),
            None,
        ),
        (
            "numeric_queue_approval",
            Some("---\nitem: a\nqueue_approval: 7\ncreated_at: 2026-11-29T10:00:00.000Z\n---\n"),
            None,
        ),
        ("unparsable", Some("---\nitem: [\n---\n"), None),
        (
            "numeric_approved_at",
            Some(
                "---\nitem: a\nqueue_approval: sha256:1\ncreated_at: 2026-11-29T10:00:00.000Z\napproved_at: 5\n---\n",
            ),
            Some(marker("a", "sha256:1", CREATED_AT, None, None)),
        ),
    ];
    for (name, text, expected) in rows {
        let folder = temp_folder(&format!("no_read_{name}"));
        fs::create_dir_all(folder.join(".run")).expect("create the run folder");
        if let Some(text) = text {
            fs::write(folder.join(".run").join("autopilot.md"), text).expect("write the marker");
        }
        assert_eq!(read_autopilot_marker(&folder), expected, "row {name}");
    }
}

/// One row of "Autopilot stops match TypeScript".
struct StopRow {
    /// The fixture file's name.
    file: &'static str,
    /// The fixture's bytes, printed by TypeScript's `writeAutopilotStop`.
    fixture: &'static str,
    /// The stop written and read back.
    stop: AutopilotStop,
}

/// The three rows of "Autopilot stops match TypeScript".
fn stop_rows() -> Vec<StopRow> {
    vec![
        StopRow {
            file: "stop-queue-unreadable.md",
            fixture: include_str!("fixtures/autopilot/stop-queue-unreadable.md"),
            stop: AutopilotStop {
                reason: String::from("queue_unreadable"),
                item: String::new(),
                change: None,
                command: String::from("osq queue approve"),
                at: String::from(CREATED_AT),
                detail: Some(String::from(
                    "openspec/queue.md: malformed queue item heading \"## [a]\"",
                )),
            },
        },
        StopRow {
            file: "stop-halted.md",
            fixture: include_str!("fixtures/autopilot/stop-halted.md"),
            stop: AutopilotStop {
                reason: String::from("halted"),
                item: String::from("stopped-item"),
                change: Some(String::from("040")),
                command: String::from("osq retry 040 1"),
                at: String::from(CREATED_AT),
                detail: Some(String::from("task 1 died:\n  verify_red")),
            },
        },
        StopRow {
            file: "stop-no-detail.md",
            fixture: include_str!("fixtures/autopilot/stop-no-detail.md"),
            stop: AutopilotStop {
                reason: String::from("not_approved"),
                item: String::from("a"),
                change: None,
                command: String::from("osq queue approve"),
                at: String::from(CREATED_AT),
                detail: None,
            },
        },
    ]
}

/// Proves "Autopilot stops match TypeScript".
///
/// Covers: rust-storage/autopilot-stops-match-typescript
#[test]
fn autopilot_stops_match_typescript() {
    for row in stop_rows() {
        let root = temp_folder(row.file);
        write_autopilot_stop(&root, &row.stop).expect("write the stop");
        let path = root.join("openspec").join(".run").join("autopilot-stop.md");
        let bytes = fs::read_to_string(&path).expect("read the stop");
        assert_eq!(bytes, row.fixture, "row {}", row.file);
        assert_eq!(
            read_autopilot_stop(&root),
            Some(row.stop),
            "row {}",
            row.file
        );
    }
}
