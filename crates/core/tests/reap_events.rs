//! Proves the loop's `lock_reaped` and `stray_stopped` event lines read into
//! their variants and write back unchanged.

use osq_core::event::{DeadReason, LockReapedData};
use osq_core::{Event, EventError, EventKind, event_line, parse_event_line};

/// The timestamp every line in this test carries.
const TIMESTAMP: &str = "2026-11-05T10:00:00.000Z";

/// Proves "Reap event lines", every row: each reap event keeps its fields,
/// names its kind, round-trips, and refuses drifted data.
///
/// Covers: rust-core/reap-event-lines
#[test]
fn reap_event_lines() {
    let crashed = r#"{"type":"lock_reaped","timestamp":"2026-11-05T10:00:00.000Z","data":{"task":"1","reason":"crashed","pid":4242,"startedAt":1762336800000}}"#;
    let envelope = parse_event_line(crashed).unwrap_or_else(|error| panic!("{crashed}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::LockReaped);
    assert_eq!(EventKind::LockReaped.name(), "lock_reaped");
    let Event::LockReaped(data) = &envelope.event else {
        panic!("{crashed}: wrong variant");
    };
    assert_eq!(data.task, "1");
    assert_eq!(data.reason, DeadReason::Crashed);
    assert_eq!(data.pid, 4242);
    assert_eq!(data.started_at, 1_762_336_800_000);
    assert_round_trip(crashed, &envelope);

    let timeout = r#"{"type":"lock_reaped","timestamp":"2026-11-05T10:00:00.000Z","data":{"task":"2","reason":"timeout","pid":0,"startedAt":0}}"#;
    let envelope = parse_event_line(timeout).unwrap_or_else(|error| panic!("{timeout}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::LockReaped);
    assert_eq!(EventKind::LockReaped.name(), "lock_reaped");
    assert_eq!(
        envelope.event,
        Event::LockReaped(LockReapedData {
            task: "2".to_owned(),
            reason: DeadReason::Timeout,
            pid: 0,
            started_at: 0,
        })
    );
    assert_round_trip(timeout, &envelope);

    let stray = r#"{"type":"stray_stopped","timestamp":"2026-11-05T10:00:00.000Z","data":{"task":"1","pid":4243,"pgid":4243}}"#;
    let envelope = parse_event_line(stray).unwrap_or_else(|error| panic!("{stray}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::StrayStopped);
    assert_eq!(EventKind::StrayStopped.name(), "stray_stopped");
    let Event::StrayStopped(data) = &envelope.event else {
        panic!("{stray}: wrong variant");
    };
    assert_eq!(data.task, "1");
    assert_eq!(data.pid, 4243);
    assert_eq!(data.pgid, 4243);
    assert_round_trip(stray, &envelope);

    let refused = [
        (
            r#"{"type":"lock_reaped","timestamp":"2026-11-05T10:00:00.000Z","data":{"task":"1","reason":"crashed","pid":4242}}"#,
            "lock_reaped",
        ),
        (
            r#"{"type":"lock_reaped","timestamp":"2026-11-05T10:00:00.000Z","data":{"task":"1","reason":"sleepy","pid":4242,"startedAt":1}}"#,
            "lock_reaped",
        ),
        (
            r#"{"type":"stray_stopped","timestamp":"2026-11-05T10:00:00.000Z","data":{"task":"1","pid":4243,"pgid":4243,"extra":1}}"#,
            "stray_stopped",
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
