//! Reading every event stream of one change.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use osq_kernel_storage::ChangeState;

use crate::model::Change;

use super::model::{Event, parse};

/// Every event stream of one change, in TypeScript's timeline order.
#[derive(Debug, Default)]
pub(crate) struct Events {
    /// The chronological timeline the `Event Timeline:` section prints.
    pub(crate) timeline: Vec<Event>,
    /// Each task stream's events, keyed by its file's task name.
    streams: BTreeMap<String, Vec<Event>>,
}

impl Events {
    /// The events of one task's own stream, or none without that stream.
    pub(crate) fn for_task(&self, task_number: &str) -> &[Event] {
        self.streams.get(task_number).map_or(&[], Vec::as_slice)
    }

    /// The task stream names that are all digits, in leading-number order.
    pub(crate) fn numeric(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .streams
            .keys()
            .filter(|name| name.bytes().all(|byte| byte.is_ascii_digit()))
            .cloned()
            .collect();
        names.sort_by(|left, right| compare_files(left, right));
        names
    }
}

/// Reads every event stream of a change.
pub(crate) fn read(change: &Change) -> Events {
    let mut streams = ChangeState::at(&change.path).event_streams();
    streams.sort_by(|(left, _), (right, _)| compare_files(left, right));

    let mut events = Events::default();
    for (task_number, text) in streams {
        let mut stream = Vec::new();
        for line in text.split('\n') {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Some(event) = parse(trimmed, &task_number) else {
                continue;
            };
            stream.push(event.clone());
            events.timeline.push(event);
        }
        events.streams.insert(task_number, stream);
    }
    events.timeline.sort_by(compare_events);
    events
}

/// Orders event files by their leading number, then by name.
fn compare_files(left: &str, right: &str) -> Ordering {
    match (leading_number(left), leading_number(right)) {
        (Some(left_number), Some(right_number)) => left_number.cmp(&right_number),
        _ => left.cmp(right),
    }
}

/// The number an event file's name leads with.
fn leading_number(name: &str) -> Option<u64> {
    let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// Orders events by their timestamp text, which for the fixed osq form is
/// also chronological.
fn compare_events(left: &Event, right: &Event) -> Ordering {
    left.timestamp.cmp(&right.timestamp)
}
