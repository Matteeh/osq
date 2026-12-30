//! Reading what each event stream of a change folder says its runs did.
//!
//! Implements: rust-storage/stream-activity
//! Implements: rust-storage/remembered-records

use std::cmp::Ordering;
use std::fs;
use std::path::Path;

use osq_kernel_specs::FileMemo;

use super::stream::{self, Event};
use super::tokens::{self, TokenUse};
use super::{costs, sizes};

/// One event stream's activity.
///
/// Implements: rust-storage/stream-activity
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamActivity {
    /// The stream's name, without `.jsonl`.
    pub stream: String,
    /// The number of `started` events.
    pub attempts: u64,
    /// Whether the first attempt reached a `done` event.
    pub first_attempt_pass: bool,
    /// Every finite event `cost`, in file order.
    pub costs: Vec<f64>,
    /// The attempts holding at least one finite cost.
    pub cost_reported_attempts: u64,
    /// The summed measures start-to-end durations, or `None` without one.
    pub measured_ms: Option<i64>,
    /// The elapsed time of the stream, or `None` when not above 0.
    pub elapsed_ms: Option<i64>,
    /// The `tokens` events summed by harness and model.
    pub tokens: Vec<TokenUse>,
}

impl StreamActivity {
    /// Whether the stream's name is a number.
    ///
    /// Implements: rust-storage/stream-activity
    #[must_use]
    pub fn is_task(&self) -> bool {
        stream_number(&self.stream).is_some()
    }
}

/// Memoised stream activities, keyed by event file path.
static ACTIVITIES: FileMemo<StreamActivity> = FileMemo::new();

/// Reads every text event stream of a change folder, ordered as the spec says.
///
/// Implements: rust-storage/stream-activity
#[must_use]
pub fn read_stream_activity(folder: &Path) -> Vec<StreamActivity> {
    let dir = folder.join(".run").join("events");
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut activities: Vec<StreamActivity> = entries
        .flatten()
        .filter_map(|entry| {
            let file_name = entry.file_name().into_string().ok()?;
            let name = file_name.strip_suffix(".jsonl")?.to_owned();
            ACTIVITIES
                .read(&entry.path(), |content| activity(&name, content))
                .ok()
        })
        .collect();
    activities.sort_by(|left, right| compare_streams(&left.stream, &right.stream));
    activities
}

/// One stream's activity from its text.
fn activity(stream: &str, content: &str) -> StreamActivity {
    let events = stream::parse(content);
    let (attempts, first_attempt_pass) = sizes::observe_attempts(&events);
    let costs = costs::collect(&events);
    StreamActivity {
        stream: stream.to_owned(),
        attempts,
        first_attempt_pass,
        costs: costs.values,
        cost_reported_attempts: costs.reported_attempts,
        measured_ms: sizes::duration_ms(&events),
        elapsed_ms: elapsed_ms(&events),
        tokens: tokens::observe(&events),
    }
}

/// Orders task streams numerically first, then the rest by name.
fn compare_streams(left: &str, right: &str) -> Ordering {
    match (stream_number(left), stream_number(right)) {
        (Some(a), Some(b)) => a.cmp(&b).then_with(|| left.cmp(right)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => left.cmp(right),
    }
}

/// A stream name's number when every byte is a digit and it fits.
fn stream_number(name: &str) -> Option<u128> {
    if !name.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    name.parse().ok()
}

/// The time from the first `started` to the last `exited`, else the time span.
fn elapsed_ms(events: &[Event]) -> Option<i64> {
    let start = events
        .iter()
        .find(|event| event.kind() == Some("started"))
        .and_then(Event::timestamp_ms);
    let end = events
        .iter()
        .rev()
        .find(|event| event.kind() == Some("exited"))
        .and_then(Event::timestamp_ms);
    let elapsed = match (start, end) {
        (Some(start), Some(end)) if end >= start => end - start,
        _ => earliest_to_latest(events)?,
    };
    (elapsed > 0).then_some(elapsed)
}

/// The time between the earliest and latest readable event timestamps.
fn earliest_to_latest(events: &[Event]) -> Option<i64> {
    let mut times = events.iter().filter_map(Event::timestamp_ms);
    let first = times.next()?;
    let (mut earliest, mut latest) = (first, first);
    for time in times {
        earliest = earliest.min(time);
        latest = latest.max(time);
    }
    Some(latest - earliest)
}
