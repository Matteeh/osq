//! Restoring a dead attempt's patch before a retry starts.

use std::fs;
use std::path::PathBuf;

use osq_core::FeatureError;
use osq_core::scope::ChangedPath;
use osq_kernel_specs::{TaskFile, read_task_file};
use osq_kernel_storage::{RetryContext, read_retry_context};
use osq_kernel_vcs::{GitVcs, Vcs};

use crate::prompt::{PriorAttempt, RestoredWork, executor_prompt_restored};

use super::{scope, start::Start};

/// The reasons a retry starts from its dead attempt's patch.
const RESTORABLE_REASONS: [&str; 2] = ["scope_violation", "undeclared_test_change"];

/// The dead patch a retry may restore and the context that qualified it.
struct DeadPatch {
    /// The patch's text.
    text: String,
    /// The task's retry context.
    context: RetryContext,
}

/// Restores the dead patch when a retry may start from it, returning the prompt to use.
///
/// Implements: rust-run/restore-from-the-dead-patch
/// Implements: rust-run/prompt-restored-work
///
/// # Errors
///
/// Returns a `Failed` error when the task file cannot be read, a snapshot
/// cannot be taken, the discard fails, or the restored prompt cannot be built.
pub(crate) fn prompt(start: &Start<'_>, before: &scope::Snapshot) -> Result<String, FeatureError> {
    let usual = start.prompt.to_owned();
    let Some(dead) = dead_patch(start) else {
        return Ok(usual);
    };
    let task_file = task_file(start)?;
    let vcs = vcs(start);
    if apply(&vcs, start, &dead.text).is_err() {
        return Ok(usual);
    }
    let changes = changes_after(start, before)?;
    let left_out = scope::disallowed(start.root, start.folder, &task_file, changes.clone());
    discard(&vcs, &left_out)?;
    if changes
        .iter()
        .all(|changed| left_out.contains(&changed.path))
    {
        return Ok(usual);
    }
    restored_prompt(start, &dead.context, left_out)
}

/// The dead patch when the setting, worktree, context and file all qualify.
fn dead_patch(start: &Start<'_>) -> Option<DeadPatch> {
    if !start.config.retry.from_dead_patch || !start.commits {
        return None;
    }
    let context = read_retry_context(start.folder, start.task);
    if context.attempt <= 1 || !restorable(&context) {
        return None;
    }
    let text = fs::read_to_string(patch_path(start)).ok()?;
    (!text.is_empty()).then_some(DeadPatch { text, context })
}

/// Whether the retry context died only on the scope or test gate.
fn restorable(context: &RetryContext) -> bool {
    context
        .reason
        .as_deref()
        .is_some_and(|reason| RESTORABLE_REASONS.contains(&reason))
}

/// The change's `.run/dead/<task>.patch` path.
fn patch_path(start: &Start<'_>) -> PathBuf {
    start
        .folder
        .join(".run")
        .join("dead")
        .join(format!("{}.patch", start.task))
}

/// Reads the task's file for its scope and test settings.
///
/// # Errors
///
/// Returns a `Failed` error when the task file cannot be read or parsed.
fn task_file(start: &Start<'_>) -> Result<TaskFile, FeatureError> {
    read_task_file(
        &start
            .folder
            .join("tasks")
            .join(format!("{}.md", start.task)),
    )
    .map_err(|error| failed(error.to_string()))
}

/// The git reader for the tree the task runs in.
fn vcs(start: &Start<'_>) -> GitVcs {
    GitVcs::new(start.root).with_timeouts(&start.config.timeouts)
}

/// Applies the patch, leaving out the change folder's records.
fn apply(vcs: &GitVcs, start: &Start<'_>, text: &str) -> Result<(), osq_kernel_vcs::VcsError> {
    let change = scope::relative(start.root, start.folder);
    let exclude = format!("{change}/*");
    vcs.apply(text, &[&exclude])
}

/// The paths changed between the before snapshot and a new snapshot.
///
/// # Errors
///
/// Returns a `Failed` error when git status cannot be read.
fn changes_after(
    start: &Start<'_>,
    before: &scope::Snapshot,
) -> Result<Vec<ChangedPath>, FeatureError> {
    let after = scope::snapshot(start.root, &start.config.timeouts)?;
    Ok(scope::changed(before, &after))
}

/// Discards the paths that would break a gate again.
///
/// # Errors
///
/// Returns a `Failed` error with git's display when discard fails.
fn discard(vcs: &GitVcs, paths: &[String]) -> Result<(), FeatureError> {
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    vcs.discard(&refs)
        .map_err(|error| failed(error.to_string()))
}

/// Builds the restored-work prompt for the attempt's prior context.
///
/// # Errors
///
/// Returns a `Failed` error when the prompt cannot be built.
fn restored_prompt(
    start: &Start<'_>,
    context: &RetryContext,
    left_out: Vec<String>,
) -> Result<String, FeatureError> {
    let prior = PriorAttempt {
        attempt: u32::try_from(context.attempt).unwrap_or(u32::MAX),
        reason: context.reason.clone(),
        output: context.output.clone(),
    };
    let restored = RestoredWork {
        patch: scope::relative(start.root, &patch_path(start)),
        left_out,
    };
    executor_prompt_restored(start.root, start.folder, start.task, &prior, &restored)
        .map_err(|error| failed(error.to_string()))
}

/// Builds the failed error for a restore step.
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
