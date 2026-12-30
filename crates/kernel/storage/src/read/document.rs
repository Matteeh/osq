//! Reading the records of one change folder that a change's page needs.
//!
//! Each reader reads the files on every call and treats a missing or unusable
//! record as absent, so one odd line never hides the rest of a change.
//!
//! Implements: rust-storage/change-document-facts

use std::fs;
use std::path::Path;

use osq_kernel_specs::parse_frontmatter;
use yaml_rust2::Yaml;

use super::task_history::{duration_ms, stream};
use super::text::{frontmatter_string, timestamp_ms};

/// The reason and time of a change's rejection.
///
/// Implements: rust-storage/change-document-facts
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejection {
    /// The rejection reason, trimmed.
    pub reason: String,
    /// The rejection time, as written.
    pub timestamp: String,
}

/// Reads the planner of a change folder, or `None` without one.
///
/// The manifest's `planner` wins over the brief's frontmatter's, each only
/// when it is non-blank text, trimmed.
///
/// Implements: rust-storage/change-document-facts
#[must_use]
pub fn read_planner(folder: &Path) -> Option<String> {
    if let Some(planner) = manifest_planner(folder) {
        return Some(planner);
    }
    let brief = fs::read_to_string(folder.join("brief.md")).ok()?;
    frontmatter_string(&brief, "planner")
        .as_deref()
        .and_then(trimmed)
}

/// The manifest's non-blank `planner`, trimmed, or `None`.
fn manifest_planner(folder: &Path) -> Option<String> {
    let path = folder.join(".run").join("manifest.json");
    let text = fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    value
        .as_object()?
        .get("planner")?
        .as_str()
        .and_then(trimmed)
}

/// Reads the rejection of a change folder, or `None` without one.
///
/// The first rejection event with a non-blank reason and a readable timestamp
/// wins; else the `reason` and `timestamp` of `.run/rejected.md` are read.
///
/// Implements: rust-storage/change-document-facts
#[must_use]
pub fn read_rejection(folder: &Path) -> Option<Rejection> {
    if let Some(rejection) = event_rejection(folder) {
        return Some(rejection);
    }
    marker_rejection(folder)
}

/// The first valid `rejected` event of `.run/events/change.jsonl`.
fn event_rejection(folder: &Path) -> Option<Rejection> {
    let path = folder.join(".run").join("events").join("change.jsonl");
    let content = fs::read_to_string(path).ok()?;
    stream::parse(&content)
        .iter()
        .filter(|event| event.kind() == Some("rejected"))
        .find_map(|event| {
            let reason = trimmed(event.text("reason")?)?;
            let timestamp = event.timestamp_text()?;
            timestamp_ms(timestamp)?;
            Some(Rejection {
                reason,
                timestamp: timestamp.to_owned(),
            })
        })
}

/// The `reason` and `timestamp` of `.run/rejected.md`'s frontmatter.
fn marker_rejection(folder: &Path) -> Option<Rejection> {
    let path = folder.join(".run").join("rejected.md");
    let content = fs::read_to_string(path).ok()?;
    let frontmatter = parse_frontmatter(&content).ok()?;
    let reason = frontmatter
        .data
        .get(&Yaml::String(String::from("reason")))?
        .as_str()
        .and_then(trimmed)?;
    let timestamp = frontmatter
        .data
        .get(&Yaml::String(String::from("timestamp")))?
        .as_str()?;
    timestamp_ms(timestamp)?;
    Some(Rejection {
        reason,
        timestamp: timestamp.to_owned(),
    })
}

/// Reads the measured milliseconds of a task's stream, or `None` without a pair.
///
/// Implements: rust-storage/change-document-facts
#[must_use]
pub fn read_measured_ms(folder: &Path, task: &str) -> Option<i64> {
    let path = folder
        .join(".run")
        .join("events")
        .join(format!("{task}.jsonl"));
    let content = fs::read_to_string(path).ok()?;
    duration_ms(&stream::parse(&content))
}

/// Trims a string, giving `None` when the result is empty.
fn trimmed(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}
