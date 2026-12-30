//! Summing task stream and planning session usage for `report --json`.

use std::collections::BTreeMap;
use std::path::Path;

use osq_kernel_storage::{ChangeEntry, Location, read_planning_sessions, read_stream_activity};
use serde_json::{Map, Value, json};

use super::js_number;

/// The durations, token and planning sums of every counted change.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Usage {
    /// The summed elapsed time of task streams that took time, in milliseconds.
    total_ms: f64,
    /// The number of task streams that took time.
    duration_streams: u64,
    /// The summed input tokens of every stream.
    input: f64,
    /// The summed cached input tokens of every stream.
    cached_input: f64,
    /// The summed output tokens of every stream.
    output: f64,
    /// The summed reasoning tokens of every stream.
    reasoning: f64,
    /// The summed total tokens of every stream.
    total_tokens: f64,
    /// The number of planning sessions.
    sessions: u64,
    /// The number of changes with at least one planning session.
    changes_with_planning: u64,
    /// The summed wall time of ended planning sessions.
    wall_seconds: f64,
    /// Each change's planning wall time, by folder.
    wall_by_change: BTreeMap<String, f64>,
    /// The summed planning input tokens.
    planning_input: f64,
    /// The summed planning output tokens.
    planning_output: f64,
    /// The summed planning cached tokens.
    planning_cached: f64,
    /// The summed planning reasoning tokens.
    planning_reasoning: f64,
    /// The summed reported planning cost.
    planning_cost: f64,
    /// The sessions that reported a cost.
    planning_cost_reported: u64,
    /// The sessions that reported a token count or a cost.
    planning_reported: u64,
}

/// Reads every non-rejected change's streams and planning sessions.
///
/// Implements: rust-report/report-usage
pub(crate) fn read(entries: &[ChangeEntry]) -> Usage {
    let mut usage = Usage::default();
    for entry in entries {
        if entry.location == Location::Rejected {
            continue;
        }
        add_streams(&mut usage, &entry.path);
        add_planning(&mut usage, &entry.folder, &entry.path);
    }
    usage
}

/// Adds one change's task stream durations and all stream tokens.
fn add_streams(usage: &mut Usage, folder: &Path) {
    for stream in read_stream_activity(folder) {
        if stream.is_task()
            && let Some(milliseconds) = stream.elapsed_ms
        {
            usage.total_ms += milliseconds_f64(milliseconds);
            usage.duration_streams += 1;
        }
        for tokens in stream.tokens {
            usage.input += tokens.input;
            usage.cached_input += tokens.cached_input;
            usage.output += tokens.output;
            usage.reasoning += tokens.reasoning;
            usage.total_tokens += tokens.total;
        }
    }
}

/// Adds one change's planning sessions, wall times, tokens and cost.
fn add_planning(usage: &mut Usage, folder: &str, path: &Path) {
    let sessions = read_planning_sessions(path);
    if sessions.is_empty() {
        return;
    }
    usage.changes_with_planning += 1;
    let mut wall = 0.0;
    for session in sessions {
        usage.sessions += 1;
        let Some(ended) = session.ended else {
            continue;
        };
        usage.wall_seconds += ended.wall_seconds;
        wall += ended.wall_seconds;
        let mut reported = false;
        add_value(&mut usage.planning_input, ended.input, &mut reported);
        add_value(&mut usage.planning_output, ended.output, &mut reported);
        add_value(&mut usage.planning_cached, ended.cached, &mut reported);
        add_value(
            &mut usage.planning_reasoning,
            ended.reasoning,
            &mut reported,
        );
        if let Some(cost) = ended.cost {
            usage.planning_cost += cost;
            usage.planning_cost_reported += 1;
            reported = true;
        }
        if reported {
            usage.planning_reported += 1;
        }
    }
    usage.wall_by_change.insert(folder.to_owned(), wall);
}

/// Adds one optional planning count and marks the session reported.
fn add_value(total: &mut f64, value: Option<f64>, reported: &mut bool) {
    if let Some(value) = value {
        *total += value;
        *reported = true;
    }
}

/// The `durations`, `planning` and `tokens` members this report writes.
///
/// Implements: rust-report/report-usage
pub(crate) fn members(usage: &Usage) -> [(&'static str, Value); 3] {
    [
        ("durations", durations(usage)),
        ("planning", planning(usage)),
        ("tokens", tokens(usage)),
    ]
}

/// Writes the `durations` member as TypeScript's report does.
fn durations(usage: &Usage) -> Value {
    let avg_ms = if usage.duration_streams > 0 {
        js_number::round(usage.total_ms / count_f64(usage.duration_streams))
    } else {
        0.0
    };
    let total_seconds = js_number::round(usage.total_ms / 1000.0);
    let avg_seconds = js_number::round(avg_ms / 1000.0);
    json!({
        "avgMs": js_number::json_number(avg_ms),
        "avgSeconds": js_number::json_number(avg_seconds),
        "formattedAvg": js_number::duration(avg_ms),
        "formattedTotal": js_number::duration(usage.total_ms),
        "totalMs": js_number::json_number(usage.total_ms),
        "totalSeconds": js_number::json_number(total_seconds),
    })
}

/// Writes the `tokens` member as TypeScript's report does.
fn tokens(usage: &Usage) -> Value {
    let both = usage.input + usage.cached_input;
    let share = if both > 0.0 {
        js_number::round((usage.cached_input / both) * 1000.0) / 10.0
    } else {
        0.0
    };
    json!({
        "cacheSharePercent": js_number::json_number(share),
        "cached_input": js_number::json_number(usage.cached_input),
        "input": js_number::json_number(usage.input),
        "output": js_number::json_number(usage.output),
        "reasoning": js_number::json_number(usage.reasoning),
        "total": js_number::json_number(usage.total_tokens),
    })
}

/// Writes the `planning` member as TypeScript's report does.
fn planning(usage: &Usage) -> Value {
    let mut wall = Map::new();
    for (change, seconds) in &usage.wall_by_change {
        wall.insert(change.clone(), js_number::json_number(*seconds));
    }
    json!({
        "changesWithPlanningRecords": usage.changes_with_planning,
        "cost": {
            "formattedTotal": js_number::reported_cost(
                usage.planning_cost,
                usage.planning_cost_reported,
            ),
            "provenance": "harness-reported",
            "total": js_number::json_number(usage.planning_cost),
        },
        "coverage": {
            "reportedSessions": usage.planning_reported,
            "totalSessions": usage.sessions,
        },
        "sessions": usage.sessions,
        "tokens": {
            "cached": js_number::json_number(usage.planning_cached),
            "input": js_number::json_number(usage.planning_input),
            "output": js_number::json_number(usage.planning_output),
            "reasoning": js_number::json_number(usage.planning_reasoning),
        },
        "wallSeconds": js_number::json_number(usage.wall_seconds),
        "wallSecondsByChange": Value::Object(wall),
    })
}

/// A millisecond count as JavaScript's number.
fn milliseconds_f64(milliseconds: i64) -> f64 {
    let magnitude = u32::try_from(milliseconds.unsigned_abs()).unwrap_or(u32::MAX);
    f64::from(magnitude)
}

/// A count as JavaScript's number.
fn count_f64(count: u64) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}
