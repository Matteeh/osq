//! The archive feature's reaction to an event that may finish a change.

use std::fs;
use std::path::Path;

use osq_core::{Envelope, EventKind, FeatureError, Output, event_line};
use osq_kernel_storage::write_durable;

use crate::archive;

/// The record of the event whose archive attempt failed.
const TRIED: &str = ".run/archive-tried";

/// The folder holding a change's task files.
const TASKS: &str = "tasks";

/// The folder holding a change's done markers.
const DONE: &str = ".run/done";

/// The folder holding a change's running task locks.
const RUNNING: &str = ".run/running";

/// The suffix of a running task lock's name.
const LOCK_SUFFIX: &str = ".pid";

/// The task file suffix a done marker's name comes from.
const TASK_SUFFIX: &str = ".md";

/// Archives a change whose tasks are all done for a finishing event.
///
/// A change that is gone or still has an open task, a remembered event and an
/// event of another kind all give an empty output and write nothing.
///
/// # Errors
///
/// Returns the archive command's failure when the archive fails, after it
/// remembers the event when the change folder is still there.
///
/// Implements: rust-archive/done-reaction
pub(crate) fn react(
    root: &Path,
    change: &Path,
    envelope: &Envelope,
) -> Result<Output, FeatureError> {
    if !matches!(
        envelope.event.kind(),
        EventKind::Done | EventKind::DoneManual | EventKind::Retry
    ) {
        return Ok(Output::text(""));
    }
    if !change.is_dir() || has_open_task(change) {
        return Ok(Output::text(""));
    }
    let Some(folder) = change
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
    else {
        return Ok(Output::text(""));
    };
    if let Some(task) = running_task(change) {
        return Err(FeatureError::failed(
            "archive",
            format!("{folder} waits for the run of task {task} to end"),
        ));
    }
    let line = format!("{}\n", event_line(envelope));
    let tried = change.join(TRIED);
    if remembered(&tried, &line) {
        return Ok(Output::text(""));
    }
    if tried.exists() {
        let _ = fs::remove_file(&tried);
    }
    match archive::run_reaction(root, &folder) {
        Ok(_) => Ok(Output::text("")),
        Err(error) => {
            if change.is_dir() && !retried_not_done(envelope.event.kind(), &error) {
                let _ = write_durable(&tried, line.as_bytes());
            }
            Err(error)
        }
    }
}

/// Whether a retry found the change not done, which leaves its markers to say so.
///
/// A retry on a change whose done markers have no done events cannot archive,
/// and the markers already say why, so the retry leaves no record.
fn retried_not_done(kind: EventKind, error: &FeatureError) -> bool {
    kind == EventKind::Retry
        && matches!(error, FeatureError::Failed { message, .. } if message.ends_with(" is not done"))
}

/// Whether the change holds a task file with no done marker.
fn has_open_task(change: &Path) -> bool {
    let Ok(entries) = fs::read_dir(change.join(TASKS)) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            return false;
        };
        let Some(task) = name.strip_suffix(TASK_SUFFIX) else {
            return false;
        };
        !change.join(DONE).join(task).exists()
    })
}

/// The first task by name whose running lock sits in the change's `.run/running/`.
fn running_task(change: &Path) -> Option<String> {
    let entries = fs::read_dir(change.join(RUNNING)).ok()?;
    entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            name.strip_suffix(LOCK_SUFFIX).map(str::to_owned)
        })
        .min()
}

/// Whether the record already holds exactly the event's line.
fn remembered(path: &Path, line: &str) -> bool {
    fs::read_to_string(path).is_ok_and(|text| text == line)
}
