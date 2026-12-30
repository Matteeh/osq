//! Reading the archived changes' change streams for overview commands.
//!
//! Only `.run/events/change.jsonl` of each archived change is read, and only
//! its `archived` and `validator_ran` lines, so one damaged change never hides
//! the others.
//!
//! Implements: rust-storage/archived-events

use std::fs;

use osq_core::event::ValidatorRanData;
use osq_core::{Event, parse_event_line};

use super::text::timestamp_ms;
use super::{ChangeEntry, Location};

/// One archived change's archive time and validator runs.
///
/// Implements: rust-storage/archived-events
#[derive(Clone, Debug, PartialEq)]
pub struct ArchivedEvents {
    /// The change folder this record belongs to.
    pub entry: ChangeEntry,
    /// The timestamp of the last `archived` event that reads as a time.
    pub archived_at: Option<String>,
    /// Every `validator_ran` event's timestamp and data, in file order.
    pub validator_runs: Vec<(String, ValidatorRanData)>,
}

/// Reads the archived changes' change streams, one record per archived entry.
///
/// Implements: rust-storage/archived-events
#[must_use]
pub fn read_archived_events(entries: &[ChangeEntry]) -> Vec<ArchivedEvents> {
    entries
        .iter()
        .filter(|entry| entry.location == Location::Archived)
        .map(archived_events)
        .collect()
}

/// Reads one archived change's change stream, tolerating every refusal.
fn archived_events(entry: &ChangeEntry) -> ArchivedEvents {
    let path = entry.path.join(".run").join("events").join("change.jsonl");
    let mut archived_at = None;
    let mut validator_runs = Vec::new();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            if !line.contains("\"archived\"") && !line.contains("\"validator_ran\"") {
                continue;
            }
            let Ok(envelope) = parse_event_line(line) else {
                continue;
            };
            match envelope.event {
                Event::Archived(_) if timestamp_ms(&envelope.timestamp).is_some() => {
                    archived_at = Some(envelope.timestamp);
                }
                Event::ValidatorRan(data) => {
                    validator_runs.push((envelope.timestamp, data));
                }
                _ => {}
            }
        }
    }
    ArchivedEvents {
        entry: entry.clone(),
        archived_at,
        validator_runs,
    }
}
