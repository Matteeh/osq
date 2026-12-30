//! Summing a stream's `tokens` events by harness and model.
//!
//! Implements: rust-storage/stream-activity

use serde_json::{Map, Value};

use super::stream::Event;

/// One harness and model's summed token counts.
///
/// Implements: rust-storage/stream-activity
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TokenUse {
    /// The harness that reported the tokens, empty when none was named.
    pub harness: String,
    /// The model that reported the tokens, absent when none was named.
    pub model: Option<String>,
    /// The input token count.
    pub input: f64,
    /// The cached input token count.
    pub cached_input: f64,
    /// The output token count.
    pub output: f64,
    /// The reasoning token count.
    pub reasoning: f64,
    /// The total token count.
    pub total: f64,
}

impl TokenUse {
    /// Adds another use's counts to this one.
    ///
    /// Implements: rust-storage/stream-activity
    pub fn add(&mut self, other: &Self) {
        self.input += other.input;
        self.cached_input += other.cached_input;
        self.output += other.output;
        self.reasoning += other.reasoning;
        self.total += other.total;
    }

    /// Adds this use to its harness and model's entry, or pushes a new entry.
    ///
    /// Implements: rust-storage/stream-activity
    pub fn add_to(self, uses: &mut Vec<Self>) {
        if let Some(existing) = uses
            .iter_mut()
            .find(|entry| entry.harness == self.harness && entry.model == self.model)
        {
            existing.add(&self);
        } else {
            uses.push(self);
        }
    }
}

/// The member names that hold each count, in priority order.
const INPUT_KEYS: [&str; 4] = ["input", "input_tokens", "promptTokens", "prompt"];
/// The output count's member names, in priority order.
const OUTPUT_KEYS: [&str; 5] = [
    "output",
    "output_tokens",
    "candidateTokens",
    "candidate",
    "completionTokens",
];
/// The reasoning count's member names, in priority order.
const REASONING_KEYS: [&str; 3] = ["reasoningTokens", "reasoning", "thinking_tokens"];
/// The total count's member names, in priority order.
const TOTAL_KEYS: [&str; 2] = ["total", "totalTokens"];

/// Sums a stream's `tokens` events by harness and model, in first-seen order.
pub(crate) fn observe(events: &[Event]) -> Vec<TokenUse> {
    let mut uses = Vec::new();
    let mut harness = String::new();
    let mut model: Option<String> = None;
    for event in events {
        let Some(data) = event.data() else {
            continue;
        };
        match event.kind() {
            Some("started") => start(data, &mut harness, &mut model),
            Some("tokens") => {
                let owner = owner(data, &harness, model.as_deref());
                token_use(owner.0, owner.1, data).add_to(&mut uses);
            }
            _ => {}
        }
    }
    uses
}

/// Applies a `started` event's harness and model to the current provenance.
fn start(data: &Map<String, Value>, harness: &mut String, model: &mut Option<String>) {
    if let Some(text) = data.get("harness").and_then(Value::as_str) {
        text.clone_into(harness);
    }
    *model = non_empty(data.get("model")).map(ToOwned::to_owned);
}

/// The harness and model a `tokens` event is attributed to.
fn owner(
    data: &Map<String, Value>,
    harness: &str,
    model: Option<&str>,
) -> (String, Option<String>) {
    let event_harness = non_empty(data.get("harness")).unwrap_or(harness);
    let event_model = match data.get("model") {
        Some(Value::Null) => None,
        Some(value) => non_empty(Some(value))
            .map(ToOwned::to_owned)
            .or_else(|| model.map(ToOwned::to_owned)),
        None => model.map(ToOwned::to_owned),
    };
    (event_harness.to_owned(), event_model)
}

/// One `tokens` event's counts.
fn token_use(harness: String, model: Option<String>, data: &Map<String, Value>) -> TokenUse {
    let input = first_number(data, &INPUT_KEYS).unwrap_or(0.0);
    let output = first_number(data, &OUTPUT_KEYS).unwrap_or(0.0);
    let reasoning = first_number(data, &REASONING_KEYS).unwrap_or(0.0);
    let reported_total = first_number(data, &TOTAL_KEYS);
    let cached_input = reported_cached(data).unwrap_or_else(|| {
        reported_total.map_or(0.0, |total| (total - input - output - reasoning).max(0.0))
    });
    let total = reported_total.unwrap_or(input + cached_input + output + reasoning);
    TokenUse {
        harness,
        model,
        input,
        cached_input,
        output,
        reasoning,
        total,
    }
}

/// The first finite number among the keys, or `None`.
fn first_number(data: &Map<String, Value>, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|key| {
        data.get(*key)
            .and_then(Value::as_f64)
            .filter(|number| number.is_finite())
    })
}

/// A reported cached input count, or `None` when no member reports one.
fn reported_cached(data: &Map<String, Value>) -> Option<f64> {
    if let Some(value) = first_number(data, &["cached_input", "cachedTokens", "cache_read_tokens"])
    {
        return Some(value);
    }
    match data.get("cache") {
        Some(Value::Number(number)) => number.as_f64().filter(|value| value.is_finite()),
        Some(Value::Object(cache)) => cache
            .get("read")
            .and_then(Value::as_f64)
            .filter(|value| value.is_finite()),
        _ => None,
    }
}

/// A non-empty string value, or `None`.
fn non_empty(value: Option<&Value>) -> Option<&str> {
    value?.as_str().filter(|text| !text.is_empty())
}
