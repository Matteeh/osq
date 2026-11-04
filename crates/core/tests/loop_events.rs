//! Proves the loop's `conflict_found` and `lane_failed` event lines read into
//! their variants and write back unchanged.

use osq_core::event::{ConflictFoundData, LaneFailedData};
use osq_core::{Event, EventError, EventKind, event_line, parse_event_line};

/// The timestamp every line in this test carries.
const TIMESTAMP: &str = "2026-11-04T10:00:00.000Z";

/// Proves "Loop event lines", every row: each loop event keeps its fields,
/// names its kind, round-trips, and refuses drifted data.
///
/// Covers: rust-core/loop-event-lines
#[test]
fn loop_event_lines() {
    let conflict = r#"{"type":"conflict_found","timestamp":"2026-11-04T10:00:00.000Z","data":{"against":"main","paths":["src/a.rs"]}}"#;
    let envelope = parse_event_line(conflict).unwrap_or_else(|error| panic!("{conflict}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::ConflictFound);
    assert_eq!(EventKind::ConflictFound.name(), "conflict_found");
    let Event::ConflictFound(data) = &envelope.event else {
        panic!("{conflict}: wrong variant");
    };
    assert_eq!(data.against, "main");
    assert_eq!(data.paths, vec!["src/a.rs"]);
    assert_round_trip(conflict, &envelope);

    let no_paths = r#"{"type":"conflict_found","timestamp":"2026-11-04T10:00:00.000Z","data":{"against":"osq/001-a","paths":[]}}"#;
    let envelope = parse_event_line(no_paths).unwrap_or_else(|error| panic!("{no_paths}: {error}"));
    assert_eq!(
        envelope.event,
        Event::ConflictFound(ConflictFoundData {
            against: "osq/001-a".to_owned(),
            paths: Vec::new(),
        })
    );
    assert_round_trip(no_paths, &envelope);

    let failed = r#"{"type":"lane_failed","timestamp":"2026-11-04T10:00:00.000Z","data":{"message":"lane panicked: boom"}}"#;
    let envelope = parse_event_line(failed).unwrap_or_else(|error| panic!("{failed}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::LaneFailed);
    assert_eq!(EventKind::LaneFailed.name(), "lane_failed");
    assert_eq!(
        envelope.event,
        Event::LaneFailed(LaneFailedData {
            message: "lane panicked: boom".to_owned(),
        })
    );
    assert_round_trip(failed, &envelope);

    let refused = [
        (
            r#"{"type":"conflict_found","timestamp":"2026-11-04T10:00:00.000Z","data":{"against":"main"}}"#,
            "conflict_found",
        ),
        (
            r#"{"type":"conflict_found","timestamp":"2026-11-04T10:00:00.000Z","data":{"against":"main","paths":["a"],"extra":1}}"#,
            "conflict_found",
        ),
        (
            r#"{"type":"lane_failed","timestamp":"2026-11-04T10:00:00.000Z","data":{}}"#,
            "lane_failed",
        ),
    ];
    for (line, kind) in refused {
        assert!(
            matches!(
                parse_event_line(line),
                Err(EventError::InvalidData { ref kind }) if kind == kind
            ),
            "{line}: not refused as invalid {kind} data"
        );
    }
}

/// Checks that writing an envelope back gives the line's own JSON value.
fn assert_round_trip(line: &str, envelope: &osq_core::Envelope) {
    assert_eq!(envelope.timestamp, TIMESTAMP);
    let written: serde_json::Value =
        serde_json::from_str(&event_line(envelope)).expect("the written line is JSON");
    let original: serde_json::Value =
        serde_json::from_str(line).expect("the original line is JSON");
    assert_eq!(written, original);
}
