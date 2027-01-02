//! Committing a verified or dead task in its change's worktree.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::RegressionReason;
use osq_kernel_config::Config;
use osq_kernel_specs::{TaskFile, read_task_file};
use osq_kernel_storage::{ChangeEntry, ChangeState, EventStream, StateRecord, StateTask};
use osq_kernel_vcs::{GitVcs, StatusEntry, Vcs};

use super::{halt, message, pause, scope, text};

/// Commits a verified task with the paths its scope audit allows, its untracked
/// test files and its records.
///
/// # Errors
///
/// Returns a `Failed` error with the command `run` when git status or the
/// commit fails, leaving every file as it was; a failed commit also records a
/// `commit_failed` halt.
///
/// Implements: rust-run/verified-task-commit
pub(crate) fn verified(
    root: &Path,
    entry: &ChangeEntry,
    task: &str,
    task_file: &TaskFile,
    config: &Config,
) -> Result<(), FeatureError> {
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let status = vcs.status().map_err(|error| failed(error.to_string()))?;
    let paths = scope::commit_paths(root, entry, task, task_file, &status);
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    let subject = format!(
        "osq: {} task {task} verified",
        message::change_id(&entry.folder)
    );
    let elapsed = message::elapsed_seconds(&entry.path, task);
    let outcome = format!("[ok] task {task} verified (elapsed: {elapsed}s)");
    let trailers = message::read_trailers(&entry.path, task);
    let text = message::format(&subject, &task_file.title, &outcome, &trailers);
    let author = config.vcs.author.as_deref().unwrap_or_default();
    match vcs.commit(&refs, &text, author) {
        Ok(_) => note(root, &entry.path, StateRecord::Done(task)).map_err(failed),
        Err(error) => {
            let detail = error.to_string();
            halt::record(&entry.path, RegressionReason::CommitFailed, &detail, config)?;
            Err(failed(text::commit_failed(task, &entry.folder, detail)))
        }
    }
}

/// Records a dead task in its change's worktree, keeping its existing patch
/// when `keep_patch` is set.
///
/// # Errors
///
/// Returns the display of the patch, discard or commit failure, leaving the
/// files as that step left them.
///
/// Implements: rust-run/dead-task-commit
/// Implements: rust-run/commit-catch-up
pub(crate) fn dead_with(
    root: &Path,
    folder: &Path,
    task: &str,
    reason: &str,
    config: &Config,
    keep_patch: bool,
) -> Result<(), String> {
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let state = ChangeState::at(folder);
    let patch_record = StateRecord::DeadPatch(task);
    if !(keep_patch && state.has(patch_record)) {
        let patch = vcs.patch(None).map_err(|error| error.to_string())?;
        state.write(patch_record, &patch).map_err(|error| {
            format!(
                "cannot write {}: {error}",
                folder.join(patch_record.path()).display()
            )
        })?;
    }
    let status = vcs.status().map_err(|error| error.to_string())?;
    let outside = pause::outside_change(root, folder, &status);
    let discard: Vec<&str> = outside.iter().map(String::as_str).collect();
    vcs.discard(&discard).map_err(|error| error.to_string())?;

    let change = scope::relative(root, folder);
    let name = folder
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let refs: Vec<String> = dead_records(&change, task)
        .into_iter()
        .filter(|record| root.join(record).exists())
        .collect();
    let paths: Vec<&str> = refs.iter().map(String::as_str).collect();
    let task_file = read_task_file(&folder.join("tasks").join(format!("{task}.md")))
        .map_err(|error| error.to_string())?;
    let subject = format!(
        "osq: {} task {task} dead, reason {reason}",
        message::change_id(&name)
    );
    let elapsed = message::elapsed_seconds(folder, task);
    let outcome = format!("[dead] task {task} dead (reason: {reason}, elapsed: {elapsed}s)");
    let trailers = message::read_trailers(folder, task);
    let text = message::format(&subject, &task_file.title, &outcome, &trailers);
    let author = config.vcs.author.as_deref().unwrap_or_default();
    vcs.commit(&paths, &text, author)
        .map_err(|error| error.to_string())?;
    note(root, folder, StateRecord::Dead(task))
}

/// Notes that the commit of `record` was made, when git does not show it.
fn note(root: &Path, folder: &Path, record: StateRecord<'_>) -> Result<(), String> {
    if !osq_kernel_storage::is_state_in_database(root) {
        return Ok(());
    }
    ChangeState::at(folder)
        .note_commit(record)
        .map_err(|error| error.to_string())
}

/// The ended tasks whose commit is missing: what git status lists, or what a
/// database has no note of.
///
/// Implements: rust-run/worktree-checks
/// Implements: rust-run/commit-catch-up
pub(crate) fn pending(
    root: &Path,
    entry: &ChangeEntry,
    status: &[StatusEntry],
    is_wanted: impl Fn(&StateTask) -> bool,
) -> Vec<String> {
    let tasks = if osq_kernel_storage::is_state_in_database(root) {
        ChangeState::at(&entry.path).uncommitted_tasks()
    } else {
        scope::pending(status, &scope::relative(root, &entry.path))
    };
    tasks
        .into_iter()
        .filter(is_wanted)
        .map(|(StateTask::Done(task) | StateTask::Dead(task))| task)
        .collect()
}

/// Whether the commit of a task that ended with `record` is missing.
///
/// Implements: rust-run/worktree-checks
pub(crate) fn is_missing(
    root: &Path,
    entry: &ChangeEntry,
    status: &[StatusEntry],
    record: StateRecord<'_>,
) -> bool {
    if osq_kernel_storage::is_state_in_database(root) {
        let tasks = ChangeState::at(&entry.path).uncommitted_tasks();
        return tasks.iter().any(|ended| ended.record() == record);
    }
    let path = record.path_in(&scope::relative(root, &entry.path));
    status.iter().any(|changed| changed.path == path)
}

/// The three records a dead task commits when they exist.
fn dead_records(change: &str, task: &str) -> [String; 3] {
    [
        StateRecord::Dead(task).path_in(change),
        StateRecord::DeadPatch(task).path_in(change),
        EventStream::Task(task).path_in(change),
    ]
}

/// Builds the failed error for a commit step.
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
