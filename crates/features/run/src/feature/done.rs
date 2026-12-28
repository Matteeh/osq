//! The done marker, done event and ticked checkbox of a passing task.

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_specs::TaskFile;
use osq_kernel_storage::{ChangeEntry, task_scope_hash, write_done_marker};

use super::{events, time};
use crate::tick::tick_task_checkbox;

/// Writes `.run/done/<task>`, appends its `done` event and ticks `tasks.md`.
///
/// # Errors
///
/// Returns a `Failed` error when a marker, event or `tasks.md` write fails.
///
/// Implements: rust-run/done-record
pub(crate) fn record(
    root: &Path,
    entry: &ChangeEntry,
    task: &str,
    task_file: &TaskFile,
) -> Result<(), FeatureError> {
    let current = task_scope_hash(root, &task_file.scope);
    let now = time::format_utc(time::now_ms());
    write_done_marker(&entry.path, task, &current, &now)
        .map_err(|error| failed_message(&error.to_string()))?;
    events::done(&entry.path, task)?;
    tick(&entry.path, task)
}

/// Ticks the task's checkbox in the change folder's `tasks.md`.
///
/// # Errors
///
/// Returns a `Failed` error when `tasks.md` cannot be written.
///
/// Implements: rust-run/done-record
/// Implements: rust-run/ended-task-recovery
pub(crate) fn tick(entry: &Path, task: &str) -> Result<(), FeatureError> {
    let path = entry.join("tasks.md");
    let Ok(content) = fs::read_to_string(&path) else {
        return Ok(());
    };
    let updated = tick_task_checkbox(&content, task);
    fs::write(&path, updated).map_err(|error| failed(&path, &error))
}

/// Builds the failed error for a done record that could not be written.
fn failed(path: &Path, error: &std::io::Error) -> FeatureError {
    FeatureError::failed("run", format!("cannot write {}: {error}", path.display()))
}

/// Builds the failed error from a done marker's display text.
fn failed_message(message: &str) -> FeatureError {
    FeatureError::failed("run", message)
}
