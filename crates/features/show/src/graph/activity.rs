//! Summing a change's task streams and planning sessions for the graph.
//!
//! Implements: rust-show/graph-activity

use std::collections::BTreeMap;
use std::path::Path;

use osq_kernel_storage::{
    PlanningSession, StreamActivity, TokenUse, read_planning_sessions, read_stream_activity,
};

/// One harness and model's summed token counts.
#[derive(Default)]
struct TokenSum {
    /// The input token count.
    input: f64,
    /// The cached input token count.
    cached_input: f64,
    /// The output token count.
    output: f64,
    /// The reasoning token count.
    reasoning: f64,
    /// The total token count.
    total: f64,
}

impl TokenSum {
    /// Adds one token use's counts to this sum.
    fn add(&mut self, tokens: &TokenUse) {
        self.input += tokens.input;
        self.cached_input += tokens.cached_input;
        self.output += tokens.output;
        self.reasoning += tokens.reasoning;
        self.total += tokens.total;
    }
}

use crate::document::value::{optional_string, signed, unsigned};
use crate::json::Value;

/// What one change's task streams and planning sessions sum to.
pub(super) struct Activity {
    /// The attempts of the change's task streams together.
    pub(super) attempts: u64,
    /// The summed task stream activity object.
    pub(super) execution: Value,
    /// The summed planning session activity object.
    pub(super) planning: Value,
}

/// Reads one change folder's task and planning activity.
pub(super) fn read(folder: &Path) -> Activity {
    let (attempts, execution) = execution(folder);
    Activity {
        attempts,
        execution,
        planning: planning(folder),
    }
}

/// The summed execution metrics of the change's task streams.
fn execution(folder: &Path) -> (u64, Value) {
    let mut metrics = Metrics::default();
    for stream in read_stream_activity(folder) {
        if stream.is_task() {
            add_stream(&mut metrics, &stream);
        }
    }
    let attempts = metrics.attempts;
    (attempts, metrics.value())
}

/// The summed planning metrics of the change's planning sessions.
fn planning(folder: &Path) -> Value {
    let sessions = read_planning_sessions(folder);
    let mut metrics = Metrics {
        attempts: u64::try_from(sessions.len()).unwrap_or(u64::MAX),
        ..Metrics::default()
    };
    for session in &sessions {
        add_session(&mut metrics, session);
    }
    metrics.value()
}

/// The running sums shared by execution and planning activity.
#[derive(Default)]
struct Metrics {
    /// The attempts or sessions in the coverage total.
    attempts: u64,
    /// The sum of reported costs.
    cost: f64,
    /// The attempts or sessions that reported a cost.
    cost_reported: u64,
    /// The token sums by harness and model.
    tokens: BTreeMap<(String, Option<String>), TokenSum>,
    /// Each measured task or ended session's duration in seconds.
    durations: Vec<f64>,
    /// The tried tasks that passed at the first attempt.
    first_reported: u64,
    /// The tried tasks.
    first_total: u64,
}

impl Metrics {
    /// Builds the execution or planning JSON object.
    fn value(&self) -> Value {
        let tokens: Vec<Value> = self
            .tokens
            .iter()
            .map(|((harness, model), tokens)| token_value(harness, model.as_deref(), tokens))
            .collect();
        let durations: Vec<Value> = self
            .durations
            .iter()
            .map(|duration| Value::number(*duration))
            .collect();
        Value::object(vec![
            (
                "cost",
                if self.cost_reported > 0 {
                    Value::number(self.cost)
                } else {
                    Value::Null
                },
            ),
            ("costCoverage", coverage(self.cost_reported, self.attempts)),
            ("tokens", Value::Array(tokens)),
            ("durations", Value::Array(durations)),
            (
                "firstAttemptPass",
                coverage(self.first_reported, self.first_total),
            ),
        ])
    }
}

/// One coverage object with its reported and total counts.
fn coverage(reported: u64, total: u64) -> Value {
    Value::object(vec![
        ("reported", Value::number(unsigned(reported))),
        ("total", Value::number(unsigned(total))),
    ])
}

/// Adds one task stream's facts to the metrics.
fn add_stream(metrics: &mut Metrics, stream: &StreamActivity) {
    metrics.attempts += stream.attempts;
    metrics.cost_reported += stream.cost_reported_attempts;
    for cost in &stream.costs {
        metrics.cost += *cost;
    }
    if let Some(milliseconds) = stream.measured_ms {
        metrics.durations.push(signed(milliseconds) / 1000.0);
    }
    if stream.attempts > 0 {
        metrics.first_total += 1;
        if stream.first_attempt_pass {
            metrics.first_reported += 1;
        }
    }
    for tokens in &stream.tokens {
        add_token(&mut metrics.tokens, tokens);
    }
}

/// Adds one planning session's facts to the metrics.
fn add_session(metrics: &mut Metrics, session: &PlanningSession) {
    let Some(ended) = &session.ended else {
        return;
    };
    metrics.durations.push(ended.wall_seconds);
    if let Some(cost) = ended.cost {
        metrics.cost += cost;
        metrics.cost_reported += 1;
    }
    if ended.input.is_none()
        && ended.output.is_none()
        && ended.cached.is_none()
        && ended.reasoning.is_none()
    {
        return;
    }
    let input = ended.input.unwrap_or(0.0);
    let output = ended.output.unwrap_or(0.0);
    let tokens = TokenUse {
        harness: session.harness.clone(),
        model: session.model.clone(),
        input,
        cached_input: ended.cached.unwrap_or(0.0),
        output,
        reasoning: ended.reasoning.unwrap_or(0.0),
        total: input + output,
    };
    add_token(&mut metrics.tokens, &tokens);
}

/// Adds one token use into its harness and model's running sum.
fn add_token(tokens: &mut BTreeMap<(String, Option<String>), TokenSum>, use_: &TokenUse) {
    let key = (use_.harness.clone(), use_.model.clone());
    tokens.entry(key).or_default().add(use_);
}

/// One token entry as the graph document prints it.
fn token_value(harness: &str, model: Option<&str>, tokens: &TokenSum) -> Value {
    Value::object(vec![
        ("harness", Value::string(harness)),
        ("model", optional_string(model)),
        ("input", Value::number(tokens.input)),
        ("cachedInput", Value::number(tokens.cached_input)),
        ("output", Value::number(tokens.output)),
        ("reasoning", Value::number(tokens.reasoning)),
        ("total", Value::number(tokens.total)),
    ])
}
