//! Translating one Claude Code stdout line into the core events it implies.

use osq_core::event::{Event, FileChangedData, TextData, TokensData, ToolData, UsageLimitData};
use osq_kernel_storage::timestamp_text;
use serde_json::{Map, Value};

use super::ClaudeStreamState;
use crate::json::{count_field, object_field, text_field};
use crate::pi::{project_relative_path, relativize_summary};

/// The longest summary kept for a tool that names no file.
const SUMMARY_MAX: usize = 60;

/// Turns one stdout line into the events Claude Code implies.
pub(super) fn events(line: &str, project_root: &str, state: &mut ClaudeStreamState) -> Vec<Event> {
    let Ok(Value::Object(event)) = serde_json::from_str::<Value>(line) else {
        return Vec::new();
    };
    match text_field(&event, "type") {
        Some("assistant") => blocks(&event)
            .filter_map(|block| said(block, project_root, state))
            .collect(),
        Some("user") => blocks(&event)
            .filter_map(|block| answered(block, project_root, state))
            .collect(),
        Some("result") => result(&event, state),
        Some("rate_limit_event") => usage_limit(&event).into_iter().collect(),
        _ => Vec::new(),
    }
}

/// The content blocks of a message line that are objects.
fn blocks(event: &Map<String, Value>) -> impl Iterator<Item = &Map<String, Value>> {
    object_field(event, "message")
        .and_then(|message| message.get("content"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
}

/// Builds the event of one block the model said, remembering what it edits.
fn said(
    block: &Map<String, Value>,
    project_root: &str,
    state: &mut ClaudeStreamState,
) -> Option<Event> {
    match text_field(block, "type")? {
        "text" => Some(Event::Text(TextData {
            text: text_field(block, "text")?.to_owned(),
        })),
        "tool_use" => {
            let tool = text_field(block, "name")?;
            let input = object_field(block, "input");
            if matches!(tool, "Edit" | "Write")
                && let Some(id) = text_field(block, "id")
                && let Some(path) = field(input, "file_path")
            {
                state.edits.insert(id.to_owned(), path.to_owned());
            }
            Some(Event::Tool(ToolData {
                tool: tool.to_owned(),
                summary: tool_summary(tool, input, project_root),
            }))
        }
        _ => None,
    }
}

/// Builds the event of one tool answer: a file changed when an edit worked.
fn answered(
    block: &Map<String, Value>,
    project_root: &str,
    state: &mut ClaudeStreamState,
) -> Option<Event> {
    let path = state.edits.remove(text_field(block, "tool_use_id")?)?;
    if block.get("is_error").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    Some(Event::FileChanged(FileChangedData {
        path: project_relative_path(&path, project_root),
    }))
}

/// Builds a tool's summary, relativized and cut like pi's summaries.
fn tool_summary(tool: &str, input: Option<&Map<String, Value>>, project_root: &str) -> String {
    let raw = match tool {
        "Read" | "Edit" | "Write" => {
            return relativize_summary(field(input, "file_path").unwrap_or_default(), project_root);
        }
        "Bash" => field(input, "command").unwrap_or_default().to_owned(),
        "Glob" | "Grep" => field(input, "pattern").unwrap_or_default().to_owned(),
        _ => input.map_or_else(
            || "{}".to_owned(),
            |input| Value::Object(input.clone()).to_string(),
        ),
    };
    relativize_summary(&raw, project_root)
        .chars()
        .take(SUMMARY_MAX)
        .collect()
}

/// Reads a non-empty string field from optional tool input.
fn field<'a>(input: Option<&'a Map<String, Value>>, key: &str) -> Option<&'a str> {
    input.and_then(|input| text_field(input, key))
}

/// Builds one `tokens` event per model of a result line and keeps its failure.
fn result(event: &Map<String, Value>, state: &mut ClaudeStreamState) -> Vec<Event> {
    state.error = None;
    if event.get("is_error").and_then(Value::as_bool) == Some(true) {
        state.error = text_field(event, "result").map(str::to_owned).or_else(|| {
            Some(format!(
                "Claude Code result: {}",
                text_field(event, "subtype")?
            ))
        });
    }
    object_field(event, "modelUsage")
        .into_iter()
        .flatten()
        .filter_map(|(model, usage)| Some(tokens(model, usage.as_object()?)))
        .collect()
}

/// Builds the `tokens` event of one model's usage.
fn tokens(model: &str, usage: &Map<String, Value>) -> Event {
    let cached = count_field(usage, "cacheReadInputTokens");
    let prompt =
        count_field(usage, "inputTokens") + cached + count_field(usage, "cacheCreationInputTokens");
    let candidate = count_field(usage, "outputTokens");
    Event::Tokens(TokensData {
        prompt_tokens: prompt,
        candidate_tokens: candidate,
        total_tokens: Some(prompt + candidate),
        cached_tokens: Some(cached),
        reasoning_tokens: usage.get("thinkingTokens").and_then(Value::as_u64),
        cost: usage.get("costUSD").and_then(Value::as_number).cloned(),
        provider: None,
        model: Some(model.to_owned()),
    })
}

/// Builds the `usage_limit` event of a limit that refused the run.
fn usage_limit(event: &Map<String, Value>) -> Option<Event> {
    let info = object_field(event, "rate_limit_info")?;
    if text_field(info, "status") != Some("rejected") {
        return None;
    }
    let resets_at = info
        .get("resetsAt")
        .and_then(Value::as_i64)
        .and_then(|seconds| seconds.checked_mul(1000))
        .map(timestamp_text);
    Some(Event::UsageLimit(UsageLimitData {
        resets_at,
        error: None,
    }))
}
