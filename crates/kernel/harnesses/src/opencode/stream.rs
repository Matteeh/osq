//! Translating one opencode 2 stdout line into the core events it implies.

use osq_core::event::{Event, FileChangedData, TextData, TokensData, ToolData, UsageLimitData};
use serde_json::{Map, Value};

use super::OpencodeStreamState;
use crate::pi::{is_usage_limit, project_relative_path, relativize_summary};

/// The longest summary kept for a tool other than read, edit and write.
const SUMMARY_MAX: usize = 60;

/// Turns one stdout line into the events opencode 2 implies.
pub(super) fn events(
    line: &str,
    project_root: &str,
    state: &mut OpencodeStreamState,
) -> Vec<Event> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let Ok(Value::Object(event)) = serde_json::from_str::<Value>(trimmed) else {
        return Vec::new();
    };
    if let Some(session) = text_field(&event, "sessionID") {
        state.session_id = Some(session.to_owned());
    }
    let Some(kind) = text_field(&event, "type") else {
        return Vec::new();
    };
    match kind {
        "tool_use" => tool_use(&event, project_root),
        "step_finish" => step_finish(&event, state),
        "text" => text_event(&event),
        "error" => error_event(&event, state),
        _ => Vec::new(),
    }
}

/// Builds the events of a `tool_use` line.
fn tool_use(event: &Map<String, Value>, project_root: &str) -> Vec<Event> {
    let Some(part) = object_field(event, "part") else {
        return Vec::new();
    };
    let Some(tool) = text_field(part, "tool") else {
        return Vec::new();
    };
    let state = object_field(part, "state");
    let input = state.and_then(|state| object_field(state, "input"));
    let summary = tool_summary(tool, input, project_root);
    let mut events = vec![Event::Tool(ToolData {
        tool: tool.to_owned(),
        summary,
    })];
    if names_a_file(tool)
        && state.and_then(|state| text_field(state, "status")) == Some("completed")
        && let Some(path) = tool_path(input)
    {
        events.push(Event::FileChanged(FileChangedData {
            path: project_relative_path(path, project_root),
        }));
    }
    events
}

/// Whether the tool changes a file.
fn names_a_file(tool: &str) -> bool {
    tool == "edit" || tool == "write"
}

/// Builds a tool's summary, relativized and cut like pi's summaries.
fn tool_summary(tool: &str, input: Option<&Map<String, Value>>, project_root: &str) -> String {
    let raw = match tool {
        "read" | "edit" | "write" => tool_path(input).unwrap_or_default().to_owned(),
        "glob" | "grep" => field(input, "pattern")
            .or_else(|| field(input, "path"))
            .unwrap_or_default()
            .to_owned(),
        "shell" | "bash" => field(input, "command").unwrap_or_default().to_owned(),
        _ => compact(input),
    };
    let relativized = relativize_summary(&raw, project_root);
    if names_a_file(tool) || tool == "read" {
        relativized
    } else {
        relativized.chars().take(SUMMARY_MAX).collect()
    }
}

/// Reads the path a file tool names, preferring `path` over `filePath`.
fn tool_path(input: Option<&Map<String, Value>>) -> Option<&str> {
    input.and_then(|input| text_field(input, "path").or_else(|| text_field(input, "filePath")))
}

/// Writes tool input as compact JSON, or `{}` when it is absent.
fn compact(input: Option<&Map<String, Value>>) -> String {
    match input {
        Some(input) => Value::Object(input.clone()).to_string(),
        None => "{}".to_owned(),
    }
}

/// Builds the `tokens` event of a `step_finish` line and adds it to the state.
fn step_finish(event: &Map<String, Value>, state: &mut OpencodeStreamState) -> Vec<Event> {
    let Some(part) = object_field(event, "part") else {
        return Vec::new();
    };
    let Some(tokens) = object_field(part, "tokens") else {
        return Vec::new();
    };
    let prompt: u64 = count_field(tokens, "input");
    let candidate: u64 = count_field(tokens, "output");
    let reasoning: u64 = count_field(tokens, "reasoning");
    let cache = object_field(tokens, "cache");
    let cached = cache.map_or(0, |cache| {
        count_field(cache, "read") + count_field(cache, "write")
    });
    let cost = part.get("cost").and_then(Value::as_number).cloned();
    state.prompt_tokens += prompt;
    state.candidate_tokens += candidate;
    state.cached_tokens += cached;
    state.reasoning_tokens += reasoning;
    if let Some(cost) = &cost {
        state.cost += cost.as_f64().unwrap_or(0.0);
    }
    vec![Event::Tokens(TokensData {
        prompt_tokens: prompt,
        candidate_tokens: candidate,
        total_tokens: Some(prompt + candidate),
        cached_tokens: Some(cached),
        reasoning_tokens: Some(reasoning),
        cost,
        provider: None,
        model: None,
    })]
}

/// Builds the `text` event of a `text` line.
fn text_event(event: &Map<String, Value>) -> Vec<Event> {
    let Some(text) = object_field(event, "part").and_then(|part| text_field(part, "text")) else {
        return Vec::new();
    };
    vec![Event::Text(TextData {
        text: text.to_owned(),
    })]
}

/// Records an error line's message and builds a usage limit when it names one.
fn error_event(event: &Map<String, Value>, state: &mut OpencodeStreamState) -> Vec<Event> {
    let Some(error) = object_field(event, "error") else {
        return Vec::new();
    };
    let message = text_field(error, "message");
    state.error = message.map(str::to_owned);
    let quota = text_field(error, "type") == Some("provider.quota");
    if quota || message.is_some_and(is_usage_limit) {
        vec![Event::UsageLimit(UsageLimitData {
            resets_at: None,
            error: message.map(str::to_owned),
        })]
    } else {
        Vec::new()
    }
}

/// Reads a non-empty string field from a JSON object.
fn text_field<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    object
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

/// Reads a non-empty string field from optional tool input.
fn field<'a>(input: Option<&'a Map<String, Value>>, key: &str) -> Option<&'a str> {
    input.and_then(|input| text_field(input, key))
}

/// Reads an object field from a JSON object.
fn object_field<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a Map<String, Value>> {
    object.get(key).and_then(Value::as_object)
}

/// Reads a whole number field, counting anything else as 0.
fn count_field(object: &Map<String, Value>, key: &str) -> u64 {
    object.get(key).and_then(Value::as_u64).unwrap_or(0)
}
