//! Reading the tokens and cost an opencode session export holds beyond a stream.

use osq_core::event::TokensData;
use serde_json::{Map, Number, Value};

use super::OpencodeStreamState;

/// Gives the counts the session export holds beyond the stream's events.
pub(super) fn remainder(export: &str, state: &OpencodeStreamState) -> Option<TokensData> {
    let Ok(Value::Object(document)) = serde_json::from_str::<Value>(export) else {
        return None;
    };
    let info = object_field(&document, "info")?;
    let prompt = session_count(info, "input").saturating_sub(state.prompt_tokens);
    let candidate = session_count(info, "output").saturating_sub(state.candidate_tokens);
    let reasoning = session_count(info, "reasoning").saturating_sub(state.reasoning_tokens);
    let cached = session_cached(info).saturating_sub(state.cached_tokens);
    if prompt == 0 && candidate == 0 && cached == 0 && reasoning == 0 {
        return None;
    }
    let session_cost = info.get("cost").and_then(Value::as_f64).unwrap_or(0.0);
    let cost = (session_cost - state.cost).max(0.0);
    Some(TokensData {
        prompt_tokens: prompt,
        candidate_tokens: candidate,
        total_tokens: Some(prompt + candidate),
        cached_tokens: Some(cached),
        reasoning_tokens: Some(reasoning),
        cost: Some(Number::from_f64(cost).unwrap_or_else(|| Number::from(0))),
        provider: None,
        model: None,
    })
}

/// Reads the session's count of the named token kind, 0 when missing.
fn session_count(info: &Map<String, Value>, key: &str) -> u64 {
    object_field(info, "tokens")
        .and_then(|tokens| tokens.get(key))
        .and_then(Value::as_u64)
        .unwrap_or(0)
}

/// Reads the session's cached tokens as cache read plus cache write.
fn session_cached(info: &Map<String, Value>) -> u64 {
    let Some(cache) = object_field(info, "tokens").and_then(|tokens| object_field(tokens, "cache"))
    else {
        return 0;
    };
    let read = cache.get("read").and_then(Value::as_u64).unwrap_or(0);
    let write = cache.get("write").and_then(Value::as_u64).unwrap_or(0);
    read + write
}

/// Reads an object field from a JSON object.
fn object_field<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a Map<String, Value>> {
    object.get(key).and_then(Value::as_object)
}
