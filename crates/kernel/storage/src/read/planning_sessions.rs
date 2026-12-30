//! Reading the planning sessions a change folder records in `.run/plan.jsonl`.
//!
//! Implements: rust-storage/planning-sessions
//! Implements: rust-storage/planning-token-models

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

/// What one planning session's exit recorded.
///
/// Implements: rust-storage/planning-sessions
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanningEnd {
    /// The wall time in seconds, 0 when none was recorded.
    pub wall_seconds: f64,
    /// The input token count, when recorded.
    pub input: Option<f64>,
    /// The output token count, when recorded.
    pub output: Option<f64>,
    /// The cached token count, when recorded.
    pub cached: Option<f64>,
    /// The reasoning token count, when recorded.
    pub reasoning: Option<f64>,
    /// The reported cost, when recorded.
    pub cost: Option<f64>,
}

/// One planning session of a change folder.
///
/// Implements: rust-storage/planning-sessions
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanningSession {
    /// The start's harness, empty without one.
    pub harness: String,
    /// The start's non-empty model, absent without one.
    pub model: Option<String>,
    /// The first exit's facts, absent without an exit.
    pub ended: Option<PlanningEnd>,
}

/// Reads a change folder's planning sessions, in start-time order.
///
/// Implements: rust-storage/planning-sessions
#[must_use]
pub fn read_planning_sessions(folder: &Path) -> Vec<PlanningSession> {
    session_records(folder)
        .into_iter()
        .map(|record| record.session)
        .collect()
}

/// The models of the sessions that recorded tokens, each once, sorted.
///
/// Implements: rust-storage/planning-token-models
pub(super) fn recorded_models(folder: &Path) -> Vec<String> {
    let mut models = BTreeSet::new();
    for record in session_records(folder) {
        if record.recorded_tokens
            && let Some(model) = &record.session.model
        {
            models.insert(model.clone());
        }
    }
    models.into_iter().collect()
}

/// One started session with its sorting time and token-recorded flag.
pub(super) struct SessionRecord {
    /// The session's public facts.
    pub(super) session: PlanningSession,
    /// Whether its first exit recorded tokens through usage or a slice.
    pub(super) recorded_tokens: bool,
    /// The timestamp of its first start.
    started_at: String,
}

/// One session's first start before the session is built.
#[derive(Default)]
struct Draft {
    /// The first start, absent until one is read.
    started: Option<Start>,
    /// The first exit's facts and whether it recorded tokens.
    ended: Option<(PlanningEnd, bool)>,
}

/// One session's first start.
struct Start {
    /// The record's timestamp.
    timestamp: String,
    /// The start's harness.
    harness: String,
    /// The start's non-empty model.
    model: Option<String>,
}

/// One parsed `plan_started` or `plan_exited` record.
struct Record {
    /// The record's session id.
    session: String,
    /// The record's kind and facts.
    outcome: Outcome,
}

/// What one parsed record says about its session.
enum Outcome {
    /// A start, with its timestamp, harness and model.
    Started {
        /// The record's timestamp.
        timestamp: String,
        /// The start's harness, empty without one.
        harness: String,
        /// The start's non-empty model.
        model: Option<String>,
    },
    /// An exit, with its facts and whether it recorded tokens.
    Exited {
        /// What the exit gives.
        end: PlanningEnd,
        /// Whether its usage or slice recorded tokens.
        tokens: bool,
    },
}

/// Reads the file's records into sorted sessions with their token flag.
fn session_records(folder: &Path) -> Vec<SessionRecord> {
    let Ok(text) = fs::read_to_string(folder.join(".run").join("plan.jsonl")) else {
        return Vec::new();
    };
    let mut drafts: Vec<(String, Draft)> = Vec::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let Some(record) = record(line) else {
            continue;
        };
        if let Some(index) = drafts
            .iter()
            .position(|(session, _)| session == &record.session)
        {
            update(&mut drafts[index].1, record.outcome);
        } else {
            let mut draft = Draft::default();
            update(&mut draft, record.outcome);
            drafts.push((record.session, draft));
        }
    }
    let mut records: Vec<SessionRecord> = drafts
        .into_iter()
        .filter_map(|(_, draft)| finish(draft))
        .collect();
    records.sort_by(|left, right| left.started_at.cmp(&right.started_at));
    records
}

/// Applies one record's outcome to a session's first start and first exit.
fn update(draft: &mut Draft, outcome: Outcome) {
    match outcome {
        Outcome::Started {
            timestamp,
            harness,
            model,
        } => {
            if draft.started.is_none() {
                draft.started = Some(Start {
                    timestamp,
                    harness,
                    model,
                });
            }
        }
        Outcome::Exited { end, tokens } => {
            if draft.ended.is_none() {
                draft.ended = Some((end, tokens));
            }
        }
    }
}

/// Builds a session record, or `None` without a start.
fn finish(draft: Draft) -> Option<SessionRecord> {
    let start = draft.started?;
    let recorded_tokens = draft.ended.as_ref().is_some_and(|(_, tokens)| *tokens);
    let ended = draft.ended.map(|(end, _)| end);
    Some(SessionRecord {
        session: PlanningSession {
            harness: start.harness,
            model: start.model,
            ended,
        },
        recorded_tokens,
        started_at: start.timestamp,
    })
}

/// Parses one line as a start or exit record, or `None` when it is neither.
fn record(line: &str) -> Option<Record> {
    let value: Value = serde_json::from_str(line).ok()?;
    let object = value.as_object()?;
    let kind = object.get("type")?.as_str()?;
    let session = non_empty_text(object.get("sessionId"))?.to_owned();
    let timestamp = non_empty_text(object.get("timestamp"))?.to_owned();
    let data = object.get("data")?.as_object()?;
    let outcome = match kind {
        "plan_started" => Outcome::Started {
            timestamp,
            harness: data
                .get("harness")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            model: non_empty_text(data.get("model")).map(ToOwned::to_owned),
        },
        "plan_exited" => Outcome::Exited {
            end: parse_end(data),
            tokens: exited_tokens(data),
        },
        _ => return None,
    };
    Some(Record { session, outcome })
}

/// An exit's wall time and usage values.
fn parse_end(data: &Map<String, Value>) -> PlanningEnd {
    let usage = data.get("usage").and_then(Value::as_object);
    let field = |key: &str| usage.and_then(|usage| finite_non_negative(usage.get(key)));
    PlanningEnd {
        wall_seconds: finite_non_negative(data.get("wallSeconds")).unwrap_or(0.0),
        input: field("inputTokens"),
        output: field("outputTokens"),
        cached: field("cachedTokens"),
        reasoning: field("reasoningTokens"),
        cost: field("cost"),
    }
}

/// Whether an exit's usage or slice recorded a token count.
fn exited_tokens(data: &Map<String, Value>) -> bool {
    let usage_tokens = data
        .get("usage")
        .and_then(Value::as_object)
        .is_some_and(|usage| {
            finite_non_negative(usage.get("inputTokens")).is_some()
                || finite_non_negative(usage.get("outputTokens")).is_some()
        });
    usage_tokens || data.get("slice").is_some_and(slice_tokens)
}

/// Whether a slice is valid and recorded an input or output token count.
fn slice_tokens(value: &Value) -> bool {
    let Some(slice) = value.as_object() else {
        return false;
    };
    if !valid_slice(slice) {
        return false;
    }
    let Some(tokens) = slice.get("tokens").and_then(Value::as_object) else {
        return false;
    };
    finite_non_negative(tokens.get("input")).is_some()
        || finite_non_negative(tokens.get("output")).is_some()
}

/// Whether a slice has every field `parsePlanningSlice` requires.
fn valid_slice(slice: &Map<String, Value>) -> bool {
    non_empty_text(slice.get("start")).is_some()
        && non_empty_text(slice.get("end")).is_some()
        && non_empty_text(slice.get("approvedAt")).is_some()
        && finite_non_negative(slice.get("turns")).is_some()
        && finite_non_negative(slice.get("activeMinutes")).is_some()
        && slice.get("tokens").is_some_and(Value::is_object)
        && valid_cost_source(slice.get("costSource"))
}

/// Whether a slice's cost source is absent, null, `harness` or `price_table`.
fn valid_cost_source(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::String(source)) => matches!(source.as_str(), "harness" | "price_table"),
        Some(_) => false,
    }
}

/// A value that is a non-empty string.
fn non_empty_text(value: Option<&Value>) -> Option<&str> {
    value?.as_str().filter(|text| !text.is_empty())
}

/// A value that is a finite number of 0 or more.
fn finite_non_negative(value: Option<&Value>) -> Option<f64> {
    value?
        .as_f64()
        .filter(|number| number.is_finite() && *number >= 0.0)
}
