//! Proves the plan feature's `plan_ran` and `plan_linted` event lines read
//! into their variants and write back unchanged.

use osq_core::event::{PlanLintOutcome, PlanLintedData, PlanRanData, PlanRunOutcome};
use osq_core::{Event, EventError, EventKind, event_line, parse_event_line};

/// The timestamp every line in this test carries.
const TIMESTAMP: &str = "2026-11-21T10:00:00.000Z";

/// Proves "Plan event lines", every row: each plan event keeps its fields,
/// names its kind, round-trips, and refuses drifted data.
///
/// Covers: rust-core/plan-event-lines
#[test]
fn plan_event_lines() {
    let planned = r#"{"type":"plan_ran","timestamp":"2026-11-21T10:00:00.000Z","data":{"outcome":"planned","harness":"pi","model":"m","duration":12,"exitCode":0,"changed":["proposal.md","tasks/1.md"]}}"#;
    let envelope = parse_event_line(planned).unwrap_or_else(|error| panic!("{planned}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::PlanRan);
    assert_eq!(EventKind::PlanRan.name(), "plan_ran");
    let Event::PlanRan(data) = &envelope.event else {
        panic!("{planned}: wrong variant");
    };
    assert_eq!(data.outcome, PlanRunOutcome::Planned);
    assert_eq!(data.model, osq_core::event::Nullable(Some("m".to_owned())));
    assert_eq!(data.exit_code, osq_core::event::Nullable(Some(0)));
    assert_eq!(data.changed, ["proposal.md", "tasks/1.md"]);
    assert_round_trip(planned, &envelope);

    let timed_out = r#"{"type":"plan_ran","timestamp":"2026-11-21T10:00:00.000Z","data":{"outcome":"timed_out","harness":"pi","model":null,"duration":1800,"exitCode":null,"changed":[],"output":"timed out"}}"#;
    let envelope =
        parse_event_line(timed_out).unwrap_or_else(|error| panic!("{timed_out}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::PlanRan);
    assert_eq!(
        envelope.event,
        Event::PlanRan(PlanRanData {
            outcome: PlanRunOutcome::TimedOut,
            harness: "pi".to_owned(),
            model: osq_core::event::Nullable(None),
            duration: serde_json::Number::from(1800),
            exit_code: osq_core::event::Nullable(None),
            changed: Vec::new(),
            output: Some("timed out".to_owned()),
        })
    );
    assert_round_trip(timed_out, &envelope);

    let lint_red = r#"{"type":"plan_linted","timestamp":"2026-11-21T10:00:00.000Z","data":{"outcome":"lint_red","errors":["proposal.md: missing ## Surface"]}}"#;
    let envelope = parse_event_line(lint_red).unwrap_or_else(|error| panic!("{lint_red}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::PlanLinted);
    assert_eq!(EventKind::PlanLinted.name(), "plan_linted");
    let Event::PlanLinted(data) = &envelope.event else {
        panic!("{lint_red}: wrong variant");
    };
    assert_eq!(data.outcome, PlanLintOutcome::LintRed);
    assert_eq!(data.errors, ["proposal.md: missing ## Surface"]);
    assert_round_trip(lint_red, &envelope);

    let ready = r#"{"type":"plan_linted","timestamp":"2026-11-21T10:00:00.000Z","data":{"outcome":"ready","errors":[]}}"#;
    let envelope = parse_event_line(ready).unwrap_or_else(|error| panic!("{ready}: {error}"));
    assert_eq!(envelope.event.kind(), EventKind::PlanLinted);
    assert_eq!(
        envelope.event,
        Event::PlanLinted(PlanLintedData {
            outcome: PlanLintOutcome::Ready,
            errors: Vec::new(),
        })
    );
    assert_round_trip(ready, &envelope);

    let refused = [
        (
            r#"{"type":"plan_ran","timestamp":"2026-11-21T10:00:00.000Z","data":{"outcome":"ready","harness":"pi","model":"m","duration":1,"exitCode":0,"changed":[]}}"#,
            "plan_ran",
        ),
        (
            r#"{"type":"plan_ran","timestamp":"2026-11-21T10:00:00.000Z","data":{"outcome":"planned","harness":"pi","model":"m","duration":1,"exitCode":0}}"#,
            "plan_ran",
        ),
        (
            r#"{"type":"plan_linted","timestamp":"2026-11-21T10:00:00.000Z","data":{"outcome":"ready"}}"#,
            "plan_linted",
        ),
        (
            r#"{"type":"plan_linted","timestamp":"2026-11-21T10:00:00.000Z","data":{"outcome":"ready","errors":[],"extra":1}}"#,
            "plan_linted",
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

/// Proves both plan outcome enums list every value in order and write and
/// read back as their strings.
///
/// Covers: rust-core/plan-event-lines
#[test]
fn plan_outcome_values() {
    let run: Vec<&str> = PlanRunOutcome::ALL
        .iter()
        .map(|outcome| outcome.as_str())
        .collect();
    assert_eq!(run, ["planned", "unchanged", "failed", "timed_out"]);
    for outcome in PlanRunOutcome::ALL {
        let json = serde_json::to_value(outcome).expect("outcome writes as JSON");
        assert_eq!(json, serde_json::Value::String(outcome.as_str().to_owned()));
        let back: PlanRunOutcome =
            serde_json::from_value(json).expect("the written outcome reads back");
        assert_eq!(back, outcome);
    }

    let lint: Vec<&str> = PlanLintOutcome::ALL
        .iter()
        .map(|outcome| outcome.as_str())
        .collect();
    assert_eq!(lint, ["ready", "lint_red"]);
    for outcome in PlanLintOutcome::ALL {
        let json = serde_json::to_value(outcome).expect("outcome writes as JSON");
        assert_eq!(json, serde_json::Value::String(outcome.as_str().to_owned()));
        let back: PlanLintOutcome =
            serde_json::from_value(json).expect("the written outcome reads back");
        assert_eq!(back, outcome);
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

/// Proves what a person wrote, or nothing, is kept in a `plan_asked` line.
///
/// Covers: rust-core/plan-asked-lines
#[test]
fn plan_asked_lines() {
    for (data, notes) in [
        (r#"{"notes":"Make it small"}"#, Some("Make it small")),
        (r#"{"notes":null}"#, None),
    ] {
        let line = format!(r#"{{"type":"plan_asked","timestamp":"{TIMESTAMP}","data":{data}}}"#);
        let envelope = parse_event_line(&line).unwrap_or_else(|error| panic!("{line}: {error}"));
        assert_eq!(envelope.event.kind(), EventKind::PlanAsked);
        assert_eq!(EventKind::PlanAsked.name(), "plan_asked");
        let Event::PlanAsked(asked) = &envelope.event else {
            panic!("{line}: wrong variant");
        };
        assert_eq!(asked.notes.0.as_deref(), notes);
        assert_round_trip(&line, &envelope);
    }
    for data in ["{}", r#"{"notes":1}"#, r#"{"notes":null,"extra":1}"#] {
        let line = format!(r#"{{"type":"plan_asked","timestamp":"{TIMESTAMP}","data":{data}}}"#);
        assert!(parse_event_line(&line).is_err(), "{line}");
    }
}
