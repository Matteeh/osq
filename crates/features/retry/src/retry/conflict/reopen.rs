//! Reopening the tasks a default-branch conflict touches.

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{Event, FailureReason, RetryData};
use osq_kernel_storage::{read_done_scope, refresh_done_marker, task_scope_hash};

use super::super::{record, text, time};
use super::tasks::{Picked, Task};

/// Reopens the picked done tasks and refreshes every kept one.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when a done marker cannot
/// be renamed or refreshed, or a `retry` event cannot be written.
///
/// Implements: rust-retry/conflict-reaction
pub(super) fn run(
    tree: &Path,
    change: &Path,
    picked: &Picked,
    tasks: &[Task],
) -> Result<(), FeatureError> {
    for id in &picked.reopened {
        let ordinal = ordinal(change, id);
        retain_done(change, id, ordinal)?;
        append_retry(change, id, ordinal)?;
    }
    refresh_done_markers(tree, change, picked, tasks)
}

/// Refreshes every kept done marker whose scope hash differs on the merged tree.
///
/// Implements: rust-retry/conflict-reaction
fn refresh_done_markers(
    tree: &Path,
    change: &Path,
    picked: &Picked,
    tasks: &[Task],
) -> Result<(), FeatureError> {
    for id in &picked.kept {
        if !id.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        if !change.join("tasks").join(format!("{id}.md")).is_file() {
            continue;
        }
        let Some(recorded) = read_done_scope(change, id) else {
            continue;
        };
        let Some(task) = tasks.iter().find(|task| task.id.as_str() == id) else {
            continue;
        };
        let current = task_scope_hash(tree, &task.scope);
        if current.hash == recorded.scope_hash {
            continue;
        }
        refresh_done_marker(
            change,
            id,
            &recorded.scope_hash,
            &current,
            &time::format_utc(time::now_ms()),
        )
        .map_err(|error| text::failed(error.to_string()))?;
    }
    Ok(())
}

/// The next retained name's ordinal for `id`.
///
/// Implements: rust-retry/conflict-reaction
fn ordinal(change: &Path, id: &str) -> u64 {
    let run = change.join(".run");
    retained(&run.join("dead"), id, ".md")
        .max(retained(&run.join("regressed"), id, ".md"))
        .max(retained(&run.join("done"), id, ""))
        + 1
}

/// The highest retained `<id>.<k><suffix>` under `dir`, or zero.
///
/// Implements: rust-retry/conflict-reaction
fn retained(dir: &Path, id: &str, suffix: &str) -> u64 {
    let prefix = format!("{id}.");
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter_map(|name| {
            let rest = name.strip_prefix(&prefix)?;
            rest.strip_suffix(suffix)
                .filter(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()))
                .and_then(|digits| digits.parse().ok())
        })
        .max()
        .unwrap_or(0)
}

/// Renames `.run/done/<id>` to `.run/done/<id>.<ordinal>`.
///
/// Implements: rust-retry/conflict-reaction
fn retain_done(change: &Path, id: &str, ordinal: u64) -> Result<(), FeatureError> {
    let done = change.join(".run").join("done");
    let from = done.join(id);
    let to = done.join(format!("{id}.{ordinal}"));
    fs::rename(&from, &to).map_err(|error| {
        text::failed(format!(
            "cannot rename {} to {}: {error}",
            from.display(),
            to.display()
        ))
    })
}

/// Appends the reopened task's `retry` event with the current time.
///
/// Implements: rust-retry/conflict-reaction
fn append_retry(change: &Path, id: &str, ordinal: u64) -> Result<(), FeatureError> {
    record::append_line(
        change,
        id,
        Event::Retry(RetryData {
            target: id.to_owned(),
            reason: FailureReason::SyncConflict,
            attempt: ordinal + 1,
            automatic: None,
        }),
    )
}
