//! Reading what a person and the planner said about a change.
//!
//! The planner's stream holds one `plan_asked` event for each planner run and
//! every text the planner wrote after it. The last of those texts is its
//! answer, because a planner says what it did when it is done.
//!
//! Implements: rust-storage/planner-talk

use std::fs;
use std::path::Path;

use osq_core::{Event, parse_event_line};

/// Who wrote a message.
///
/// Implements: rust-storage/planner-talk
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// The person who started the planner run.
    Person,
    /// The planner.
    Planner,
}

/// One message of the conversation about a plan.
///
/// Implements: rust-storage/planner-talk
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TalkMessage {
    /// Who wrote it.
    pub from: Speaker,
    /// The text, as it was written.
    pub text: String,
    /// When it was recorded.
    pub at: String,
}

/// Reads the conversation about a change's plan, oldest message first.
///
/// A line that does not read is left out, and a missing stream is an empty
/// conversation.
///
/// Implements: rust-storage/planner-talk
#[must_use]
pub fn read_planner_talk(folder: &Path) -> Vec<TalkMessage> {
    let path = folder.join(".run").join("events").join("planner.jsonl");
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut messages = Vec::new();
    let mut answer = None;
    for envelope in text.lines().filter_map(|line| parse_event_line(line).ok()) {
        let at = envelope.timestamp;
        match envelope.event {
            Event::PlanAsked(asked) => {
                messages.extend(answer.take());
                messages.extend(asked.notes.0.map(|text| TalkMessage {
                    from: Speaker::Person,
                    text,
                    at,
                }));
            }
            Event::Text(said) => {
                answer = Some(TalkMessage {
                    from: Speaker::Planner,
                    text: said.text,
                    at,
                });
            }
            _ => {}
        }
    }
    messages.extend(answer);
    messages
}
