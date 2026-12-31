//! Reading the records of one change folder that a change's page needs.
//!
//! Each reader reads the files on every call and treats a missing or unusable
//! record as absent, so one odd line never hides the rest of a change.
//!
//! Implements: rust-storage/change-document-facts
//! Implements: rust-storage/remembered-records

use std::path::Path;

use osq_kernel_specs::{FileMemo, parse_frontmatter};
use serde_json::Value;
use yaml_rust2::Yaml;

use super::steps::first_approval;
use super::task_history::{duration_ms, stream};
use super::text::{frontmatter_string, timestamp_ms};
use crate::files;

/// When a change was created, approved and archived.
///
/// Implements: rust-storage/change-times
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChangeTimes {
    /// The brief's date, else the manifest's `createdAt`.
    pub created: Option<String>,
    /// The manifest's `approvedAt`, else the first approval event's time, while
    /// `.run/approved` exists.
    pub approved: Option<String>,
    /// The last readable `archived` event's time.
    pub archived: Option<String>,
}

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
    let brief = files::read(&folder.join("brief.md")).ok()?;
    frontmatter_string(&brief, "planner")
        .as_deref()
        .and_then(trimmed)
}

/// The manifest's non-blank `planner`, trimmed, or `None`.
fn manifest_planner(folder: &Path) -> Option<String> {
    let path = folder.join(".run").join("manifest.json");
    let text = files::read(&path).ok()?;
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
    let content = files::read(&path).ok()?;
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
    let content = files::read(&path).ok()?;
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

/// Reads how long agents worked on a task in milliseconds, or `None` without a pair.
///
/// Implements: rust-storage/change-document-facts
#[must_use]
pub fn read_measured_ms(folder: &Path, task: &str) -> Option<i64> {
    let path = folder
        .join(".run")
        .join("events")
        .join(format!("{task}.jsonl"));
    let content = files::read(&path).ok()?;
    duration_ms(&stream::parse(&content))
}

/// Reads when a change was created, approved and archived.
///
/// Implements: rust-storage/change-times
#[must_use]
pub fn read_change_times(folder: &Path) -> ChangeTimes {
    let (manifest_created, manifest_approved) = manifest_times(folder);
    let approved = if files::exists(&folder.join(".run").join("approved")) {
        manifest_approved.or_else(|| first_approval(folder).map(|approval| approval.at))
    } else {
        None
    };
    ChangeTimes {
        created: brief_date(folder).or(manifest_created),
        approved,
        archived: archived_time(folder),
    }
}

/// The brief's trimmed, non-blank frontmatter `date`, if any.
fn brief_date(folder: &Path) -> Option<String> {
    let brief = files::read(&folder.join("brief.md")).ok()?;
    let date = frontmatter_string(&brief, "date")?;
    trimmed(&date)
}

/// The manifest's readable `createdAt` and `approvedAt`, if any.
fn manifest_times(folder: &Path) -> (Option<String>, Option<String>) {
    let path = folder.join(".run").join("manifest.json");
    let Ok(text) = files::read(&path) else {
        return (None, None);
    };
    let Ok(Value::Object(manifest)) = serde_json::from_str(&text) else {
        return (None, None);
    };
    (
        readable_time(manifest.get("createdAt")),
        readable_time(manifest.get("approvedAt")),
    )
}

/// A string value that reads as a timestamp, as written.
fn readable_time(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    timestamp_ms(text).map(|_| text.to_owned())
}

/// Memoised archive times, keyed by change stream path.
static ARCHIVED_TIMES: FileMemo<Option<String>> = FileMemo::new();

/// The last readable `archived` event's time in `change.jsonl`, if any.
fn archived_time(folder: &Path) -> Option<String> {
    let path = folder.join(".run").join("events").join("change.jsonl");
    files::remembered(&ARCHIVED_TIMES, &path, archived_time_of)
        .ok()
        .flatten()
}

/// The last readable `archived` event's time in a change stream's text.
fn archived_time_of(content: &str) -> Option<String> {
    stream::parse(content)
        .iter()
        .filter(|event| event.kind() == Some("archived"))
        .filter_map(|event| {
            let timestamp = event.timestamp_text()?;
            timestamp_ms(timestamp).map(|_| timestamp.to_owned())
        })
        .next_back()
}

/// Trims a string, giving `None` when the result is empty.
fn trimmed(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}
