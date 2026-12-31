//! The conversation with the planner: what it is told, and what is kept of it.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use osq_core::event::{Envelope, Event, Nullable, PlanAskedData};
use osq_core::{Call, FeatureError, Reply};
use osq_kernel_storage::{ChangeState, EventStream, Speaker, TalkMessage, read_planner_talk};
use serde_json::json;

use super::time::format_utc;
use crate::files;

/// What a planner is asked to end with when a person wrote to it.
const CLOSING: &str = "When you are done, end with a short message to the person in plain words: what you changed, or the one question you need answered.";

/// Records that a planner run starts, with what the person wrote.
///
/// # Errors
///
/// Returns a `Failed` error for command `plan` when the event cannot be
/// appended.
///
/// Implements: rust-plan/planner-talk
pub(super) fn ask(folder: &Path, notes: Option<&str>, now_ms: i64) -> Result<(), FeatureError> {
    let envelope = Envelope {
        timestamp: format_utc(now_ms),
        event: Event::PlanAsked(PlanAskedData {
            notes: Nullable(notes.map(str::to_owned)),
        }),
    };
    ChangeState::at(folder)
        .append_event(EventStream::Planner, &envelope)
        .map_err(|error| FeatureError::failed("plan", error.to_string()))
}

/// The plan prompt, followed by what was said before and the new notes.
///
/// `said` is the conversation before these notes.
///
/// Implements: rust-plan/planner-talk
/// Implements: rust-plan/plan-run-worker
pub(super) fn prompt(
    folder: &Path,
    said: &[TalkMessage],
    notes: Option<&str>,
) -> Result<String, String> {
    let path = folder.join("plan-prompt.md");
    let mut text = fs::read_to_string(&path)
        .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let Some(notes) = notes else {
        return Ok(text);
    };
    if !said.is_empty() {
        text.push_str("\n\n## The conversation so far");
        for message in said {
            let _ = write!(text, "\n\n{}:\n\n{}", name(message.from), message.text);
        }
    }
    let _ = write!(text, "\n\n## Notes from the human\n\n{notes}\n\n{CLOSING}");
    Ok(text)
}

/// The name a prompt gives a speaker.
fn name(speaker: Speaker) -> &'static str {
    match speaker {
        Speaker::Person => "The person",
        Speaker::Planner => "You",
    }
}

/// Answers the `talk` operation with the conversation about a change's plan.
///
/// # Errors
///
/// Returns the refusals of "Plan file operations" for the change.
///
/// Implements: rust-plan/planner-talk
pub(crate) fn talk(call: &Call) -> Result<Reply, FeatureError> {
    let folder = files::change_folder(call)?;
    let messages: Vec<_> = read_planner_talk(&folder)
        .into_iter()
        .map(|message| {
            let from = match message.from {
                Speaker::Person => "person",
                Speaker::Planner => "planner",
            };
            json!({"from": from, "text": message.text, "at": message.at})
        })
        .collect();
    Ok(Reply::json(json!({ "messages": messages })))
}
