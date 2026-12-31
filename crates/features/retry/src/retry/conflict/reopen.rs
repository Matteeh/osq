//! Reopening the tasks a default-branch conflict touches.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{Event, FailureReason, RetryData};
use osq_kernel_storage::{
    ChangeState, StateRecord, read_done_scope, refresh_done_marker, task_scope_hash,
};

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
        record::keep(
            change,
            id,
            &[StateRecord::Done(id)],
            ordinal,
            Event::Retry(RetryData {
                target: id.clone(),
                reason: FailureReason::SyncConflict,
                attempt: ordinal + 1,
                automatic: None,
            }),
        )?;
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
    let state = ChangeState::at(change);
    state
        .last_kept(StateRecord::Dead(id))
        .max(state.last_kept(StateRecord::Regressed(id)))
        .max(state.last_kept(StateRecord::Done(id)))
        + 1
}
