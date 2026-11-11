//! The task's event stream and the cutoff an automatic budget counts from.

use std::cmp::Ordering;
use std::fs;
use std::path::Path;

use osq_core::event::FailureReason;
use osq_core::{Envelope, Event, parse_event_line};

/// One task's readable events, in file order.
pub(super) struct Stream {
    /// Every line rust-core accepts, and no other.
    events: Vec<Envelope>,
}

impl Stream {
    /// Reads the lines of `.run/events/<task>.jsonl` that rust-core accepts.
    ///
    /// Implements: rust-retry/dead-reaction
    pub(super) fn read(change: &Path, task: &str) -> Self {
        let path = change
            .join(".run")
            .join("events")
            .join(format!("{task}.jsonl"));
        let text = fs::read_to_string(path).unwrap_or_default();
        let events = text
            .lines()
            .filter_map(|line| parse_event_line(line).ok())
            .collect();
        Self { events }
    }

    /// The later of the approval time and the last manual retry time.
    ///
    /// Implements: rust-retry/dead-reaction
    pub(super) fn cutoff(&self, change: &Path) -> Option<String> {
        match (approved_at(change), self.manual_retry()) {
            (Some(approved), Some(manual)) => Some(later(approved, manual)),
            (Some(approved), None) => Some(approved),
            (None, manual) => manual,
        }
    }

    /// The automatic retries spent on a reason other than a provider outage.
    ///
    /// Implements: rust-retry/dead-reaction
    pub(super) fn automatic(&self, cutoff: Option<&str>) -> u64 {
        self.count(cutoff, false)
    }

    /// The automatic retries spent on a provider outage.
    ///
    /// Implements: rust-retry/provider-retry
    pub(super) fn provider(&self, cutoff: Option<&str>) -> u64 {
        self.count(cutoff, true)
    }

    /// The automatic retries of one reason class at or after the cutoff.
    ///
    /// Implements: rust-retry/dead-reaction
    /// Implements: rust-retry/provider-retry
    fn count(&self, cutoff: Option<&str>, provider: bool) -> u64 {
        let mut spent = 0_u64;
        for envelope in &self.events {
            let Event::Retry(data) = &envelope.event else {
                continue;
            };
            if data.automatic != Some(true) {
                continue;
            }
            if (data.reason == FailureReason::ProviderUnavailable) != provider {
                continue;
            }
            if !at_or_after(&envelope.timestamp, cutoff) {
                continue;
            }
            spent += 1;
        }
        spent
    }

    /// The timestamp of the last `retry` event that was not automatic.
    ///
    /// Implements: rust-retry/dead-reaction
    fn manual_retry(&self) -> Option<String> {
        self.events
            .iter()
            .rev()
            .find_map(|envelope| match &envelope.event {
                Event::Retry(data) if data.automatic != Some(true) => {
                    Some(envelope.timestamp.clone())
                }
                _ => None,
            })
    }
}

/// The `.run/manifest.json` `approvedAt` string, when the file holds one.
///
/// Implements: rust-retry/dead-reaction
fn approved_at(change: &Path) -> Option<String> {
    let path = change.join(".run").join("manifest.json");
    let text = fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    value.get("approvedAt")?.as_str().map(str::to_owned)
}

/// The later of two timestamps, as text.
///
/// Implements: rust-retry/dead-reaction
fn later(first: String, second: String) -> String {
    if first.cmp(&second) == Ordering::Less {
        second
    } else {
        first
    }
}

/// Whether `timestamp` is not before `cutoff`, with no cutoff counting all.
///
/// Implements: rust-retry/dead-reaction
fn at_or_after(timestamp: &str, cutoff: Option<&str>) -> bool {
    cutoff.is_none_or(|cutoff| timestamp.cmp(cutoff) != Ordering::Less)
}
