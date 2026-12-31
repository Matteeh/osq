//! Measuring one change folder's task streams as TypeScript's report does.
//!
//! Implements: rust-storage/task-sizes
//! Implements: rust-storage/remembered-records

use std::cmp::Ordering;
use std::fs;
use std::path::Path;

use osq_kernel_specs::{FileMemo, parse_task_file};
use serde_json::Value;

use crate::files;

use super::stream::{self, Event};

/// The scope-file resolver generation that measured a task.
///
/// Implements: rust-storage/task-sizes
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopeResolver {
    /// A stream without a `scopeResolver` member.
    Legacy,
    /// A stream whose `scopeResolver` is the number 2.
    Second,
    /// A stream with any other `scopeResolver`, including `null`.
    Other,
}

/// One measured task of a change folder.
///
/// Implements: rust-storage/task-sizes
#[derive(Clone, Debug, PartialEq)]
pub struct TaskSize {
    /// The task id, from its `tasks/<task>.md` name.
    pub task: String,
    /// The task file's title, or empty text without one.
    pub title: String,
    /// The number of the task file's acceptance items.
    pub acceptance_lines: usize,
    /// The task's scope files, from its last end measure or its first start.
    pub scope_files: f64,
    /// The resolver generation of the task's first start measure.
    pub resolver: ScopeResolver,
    /// The number of `started` events.
    pub attempts: u64,
    /// Whether the first attempt reached a `done` event.
    pub first_attempt_pass: bool,
    /// The summed measures start-to-end durations, or `None` without one.
    pub duration_ms: Option<i64>,
}

/// Reads one change folder's measured tasks, ordered by their task ids.
///
/// Implements: rust-storage/task-sizes
#[must_use]
pub fn read_task_sizes(folder: &Path) -> Vec<TaskSize> {
    let dir = folder.join("tasks");
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.strip_suffix(".md").is_some())
        .collect();
    names.sort_by(|left, right| compare_names(left, right));
    names
        .into_iter()
        .filter_map(|name| task_size(folder, &name))
        .collect()
}

/// Memoised event-file measurements, with empty title and no acceptance items.
static EVENT_SIZES: FileMemo<Option<TaskSize>> = FileMemo::new();

/// Memoised task-file titles and acceptance counts.
static TASK_METADATA: FileMemo<(String, usize)> = FileMemo::new();

/// One task file's measured size, or `None` without a readable measured stream.
fn task_size(folder: &Path, file_name: &str) -> Option<TaskSize> {
    let task = file_name.strip_suffix(".md")?;
    let path = folder
        .join(".run")
        .join("events")
        .join(format!("{task}.jsonl"));
    let size = files::remembered(&EVENT_SIZES, &path, event_size).ok()??;
    let (title, acceptance_lines) = metadata(folder, task);
    Some(TaskSize {
        task: task.to_owned(),
        title,
        acceptance_lines,
        ..size
    })
}

/// One task's event-file measure, with an empty title and no acceptance items.
fn event_size(content: &str) -> Option<TaskSize> {
    let events = stream::parse(content);
    let start = events
        .iter()
        .find(|event| start_scope_files(event).is_some())?;
    let start_scope_files = start_scope_files(start)?;
    let (attempts, first_attempt_pass) = observe_attempts(&events);
    Some(TaskSize {
        task: String::new(),
        title: String::new(),
        acceptance_lines: 0,
        scope_files: measured_scope_files(&events, start_scope_files),
        resolver: resolver(start),
        attempts,
        first_attempt_pass,
        duration_ms: duration_ms(&events),
    })
}

/// The finite, non-negative `scopeFiles` of one start measure, or `None`.
fn start_scope_files(event: &Event) -> Option<f64> {
    if event.kind() != Some("measures") || event.text("phase") != Some("start") {
        return None;
    }
    event.number("scopeFiles").filter(|files| *files >= 0.0)
}

/// The resolver generation of one start measure's data.
fn resolver(event: &Event) -> ScopeResolver {
    match event.raw("scopeResolver") {
        None => ScopeResolver::Legacy,
        Some(Value::Number(number)) if number.as_f64() == Some(2.0) => ScopeResolver::Second,
        Some(_) => ScopeResolver::Other,
    }
}

/// The last end measure's scope hash count, else the start measure's size.
fn measured_scope_files(events: &[Event], start_scope_files: f64) -> f64 {
    for event in events.iter().rev() {
        if event.kind() != Some("measures") || event.text("phase") != Some("end") {
            continue;
        }
        if let Some(Value::Object(hashes)) = event.raw("scopeHashes") {
            let count = u32::try_from(hashes.len()).unwrap_or(u32::MAX);
            return f64::from(count);
        }
    }
    start_scope_files
}

/// The attempt count and whether the first attempt reached `done`.
pub(crate) fn observe_attempts(events: &[Event]) -> (u64, bool) {
    let mut attempts = 0;
    let mut first_attempt_active = false;
    let mut first_attempt_resolved = false;
    let mut first_attempt_pass = false;
    for event in events {
        match event.kind() {
            Some("started") => {
                attempts += 1;
                if first_attempt_active {
                    first_attempt_resolved = true;
                    first_attempt_active = false;
                } else if !first_attempt_resolved {
                    first_attempt_active = true;
                }
            }
            Some("done") => {
                if first_attempt_active && !first_attempt_resolved {
                    first_attempt_pass = true;
                    first_attempt_resolved = true;
                    first_attempt_active = false;
                }
            }
            Some("dead" | "regressed") if first_attempt_active && !first_attempt_resolved => {
                first_attempt_resolved = true;
                first_attempt_active = false;
            }
            _ => {}
        }
    }
    (attempts, first_attempt_pass)
}

/// How long agents worked on a task: the summed `measures` pairs, or without
/// one the summed time from each `started` event to its `exited` event.
pub(crate) fn duration_ms(events: &[Event]) -> Option<i64> {
    paired_ms(events, |event| match (event.kind(), event.text("phase")) {
        (Some("measures"), Some("start")) => Some(Edge::Open),
        (Some("measures"), Some("end")) => Some(Edge::Close),
        _ => None,
    })
    .or_else(|| {
        paired_ms(events, |event| match event.kind() {
            Some("started") => Some(Edge::Open),
            Some("exited") => Some(Edge::Close),
            _ => None,
        })
    })
}

/// The end of a timed stretch an event marks.
enum Edge {
    /// The stretch starts here.
    Open,
    /// The stretch ends here.
    Close,
}

/// The summed time between each open event and the next close one, or `None`
/// without a pair whose close is not earlier than its open.
fn paired_ms(events: &[Event], edge: impl Fn(&Event) -> Option<Edge>) -> Option<i64> {
    let mut open_at = None;
    let mut total = None;
    for event in events {
        match edge(event) {
            Some(Edge::Open) => open_at = event.timestamp_ms(),
            Some(Edge::Close) => {
                if let (Some(open), Some(close)) = (open_at.take(), event.timestamp_ms())
                    && close >= open
                {
                    total = Some(total.unwrap_or(0) + close - open);
                }
            }
            None => {}
        }
    }
    total
}

/// A task file's title and acceptance count, empty and 0 without a parse.
fn metadata(folder: &Path, task: &str) -> (String, usize) {
    let path = folder.join("tasks").join(format!("{task}.md"));
    TASK_METADATA.read(&path, task_metadata).unwrap_or_default()
}

/// A task file's title and acceptance count from its text.
fn task_metadata(text: &str) -> (String, usize) {
    match parse_task_file(text) {
        Ok(file) => (file.title, file.acceptance.len()),
        Err(_) => (String::new(), 0),
    }
}

/// Orders two names by leading number when both have one, else by bytes.
fn compare_names(left: &str, right: &str) -> Ordering {
    match (leading_number(left), leading_number(right)) {
        (Some(a), Some(b)) => a.cmp(&b).then_with(|| left.cmp(right)),
        _ => left.cmp(right),
    }
}

/// The number a name leads with, or `None` when it leads with no digit.
fn leading_number(name: &str) -> Option<u128> {
    let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}
