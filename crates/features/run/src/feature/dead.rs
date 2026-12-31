//! Recording a task that died: its marker and its `dead` event.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{DeadData, DeadReason, Event, RegressionReason};
use osq_kernel_config::Config;
use osq_kernel_storage::{EventStream, StateRecord};

use super::{commit, events, halt, text};

/// What a death needs to be committed in the change's osq worktree.
pub(crate) struct Death<'a> {
    /// The root of the tree the change lives in.
    pub(crate) root: &'a Path,
    /// The config with the author and the git timeouts.
    pub(crate) config: &'a Config,
    /// Whether the change lives in a worktree rather than the checkout.
    pub(crate) commits: bool,
}

/// Writes the dead marker and appends the task's `dead` event.
///
/// # Errors
///
/// Returns a `Failed` error with the command `run` when the marker or the
/// event file cannot be created or written.
///
/// Implements: rust-run/dead-record
pub(crate) fn record(
    folder: &Path,
    task: &str,
    reason: DeadReason,
    marker: &str,
) -> Result<(), FeatureError> {
    events::append_with(
        folder,
        StateRecord::Dead(task),
        marker,
        EventStream::Task(task),
        dead_event(task, reason),
    )
}

/// Records a task's death and returns the failed ending it leaves.
///
/// In an osq worktree it also saves the agent's patch, discards its files
/// outside the change folder and commits the dead records.
///
/// # Errors
///
/// Returns the failure from `record`, the ending that names the death, or the
/// ending that adds a failed dead commit.
///
/// Implements: rust-run/dead-record
/// Implements: rust-run/dead-task-commit
pub(crate) fn kill<T>(
    folder: &Path,
    name: &str,
    task: &str,
    reason: DeadReason,
    marker: &str,
    death: &Death<'_>,
) -> Result<T, FeatureError> {
    record(folder, task, reason, marker)?;
    commit_records(death, folder, name, task, reason, false)?;
    Err(failed_text(text::died(task, name, reason.as_str())))
}

/// Commits a dead task's records in its worktree and records the halt when git
/// refuses the commit.
///
/// # Errors
///
/// Returns a `Failed` error when the commit fails, after recording the halt,
/// and when the halt itself cannot be recorded.
///
/// Implements: rust-run/dead-task-commit
/// Implements: rust-run/ended-task-recovery
pub(crate) fn commit_records(
    death: &Death<'_>,
    folder: &Path,
    name: &str,
    task: &str,
    reason: DeadReason,
    keep_patch: bool,
) -> Result<(), FeatureError> {
    if !death.commits {
        return Ok(());
    }
    if let Err(error) = commit::dead_with(
        death.root,
        folder,
        task,
        reason.as_str(),
        death.config,
        keep_patch,
    ) {
        halt::record(folder, RegressionReason::CommitFailed, &error, death.config)?;
        return Err(failed_text(text::commit_failed_dead(
            task,
            name,
            reason.as_str(),
            error,
        )));
    }
    Ok(())
}

/// Appends one `dead` event to the task's stream.
///
/// # Errors
///
/// Returns a `Failed` error when the event cannot be written.
///
/// Implements: rust-run/dead-record
/// Implements: rust-run/ended-task-recovery
pub(crate) fn append_event(
    folder: &Path,
    task: &str,
    reason: DeadReason,
) -> Result<(), FeatureError> {
    events::append(folder, EventStream::Task(task), dead_event(task, reason))
}

/// The `dead` event for `task` with `reason`.
fn dead_event(task: &str, reason: DeadReason) -> Event {
    Event::Dead(DeadData {
        task: task.to_owned(),
        reason,
    })
}

/// Builds the failed error that names a death.
fn failed_text(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
