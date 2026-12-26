//! Proves the `trial_conflict` event lines read into their variant and write
//! back unchanged.

use osq_core::event::TrialConflictData;
use osq_core::{Event, EventError, EventKind, event_line, parse_event_line};

/// The timestamp every line in this test carries.
const TIMESTAMP: &str = "2026-12-23T14:22:53.753Z";

/// Proves "Trial conflict event lines", every row: each trial conflict event
/// keeps its fields, names its kind, round-trips, and refuses drifted data.
///
/// Covers: rust-core/trial-conflict-event-lines
#[test]
fn trial_conflict_event_lines() {
    let default_branch = r#"{"type":"trial_conflict","timestamp":"2026-12-23T14:22:53.753Z","data":{"side":"main","kind":"default-branch","paths":["crates/a.rs"]}}"#;
    let envelope = parse_event_line(default_branch)
        .unwrap_or_else(|error| panic!("{default_branch}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::TrialConflict);
    assert_eq!(EventKind::TrialConflict.name(), "trial_conflict");
    assert_eq!(
        envelope.event,
        Event::TrialConflict(TrialConflictData {
            side: "main".to_owned(),
            kind: "default-branch".to_owned(),
            paths: vec!["crates/a.rs".to_owned()],
        })
    );
    assert_round_trip(default_branch, &envelope);

    let change = r#"{"type":"trial_conflict","timestamp":"2026-12-23T14:22:53.753Z","data":{"side":"012-other","kind":"change","paths":[]}}"#;
    let envelope = parse_event_line(change).unwrap_or_else(|error| panic!("{change}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::TrialConflict);
    assert_eq!(
        envelope.event,
        Event::TrialConflict(TrialConflictData {
            side: "012-other".to_owned(),
            kind: "change".to_owned(),
            paths: Vec::new(),
        })
    );
    assert_round_trip(change, &envelope);

    let refused = [
        r#"{"type":"trial_conflict","timestamp":"2026-12-23T14:22:53.753Z","data":{"side":"main","kind":"change"}}"#,
        r#"{"type":"trial_conflict","timestamp":"2026-12-23T14:22:53.753Z","data":{"side":"main","kind":"change","paths":[],"extra":1}}"#,
    ];
    for line in refused {
        assert!(
            matches!(
                parse_event_line(line),
                Err(EventError::InvalidData { ref kind }) if kind == "trial_conflict"
            ),
            "{line}: not refused as invalid trial_conflict data"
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
