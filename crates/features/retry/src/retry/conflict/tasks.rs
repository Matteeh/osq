//! Reading task scopes and splitting conflicted paths by ownership.

use std::fs;
use std::path::Path;

use osq_core::{FeatureError, TaskId, scope_covers_path};
use osq_kernel_specs::read_task_file;
use osq_kernel_storage::{ChangeState, StateRecord};

use super::super::text;

/// One task's id, scope and done marker, in task order.
pub(super) struct Task {
    /// The task's id, as its file name gives it.
    pub(super) id: TaskId,
    /// The task file's scope entries.
    pub(super) scope: Vec<String>,
    /// Whether the task's done record exists.
    pub(super) done: bool,
}

/// The done tasks a conflict reopens and keeps.
pub(super) struct Picked {
    /// The reopened tasks, in task order.
    pub(super) reopened: Vec<String>,
    /// The kept done tasks before the first owning task, in task order.
    pub(super) kept: Vec<String>,
}

/// Reads every `tasks/<n>.md` in task order.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when a task file cannot be
/// read or parsed.
///
/// Implements: rust-retry/conflict-reaction
pub(super) fn read(change: &Path) -> Result<Vec<Task>, FeatureError> {
    let Ok(entries) = fs::read_dir(change.join("tasks")) else {
        return Ok(Vec::new());
    };
    let mut tasks: Vec<(TaskId, Task)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(id) = name.strip_suffix(".md") else {
            continue;
        };
        let plan = read_task_file(&path).map_err(|error| text::failed(error.to_string()))?;
        let id = TaskId::new(id);
        let done = ChangeState::at(change).has(StateRecord::Done(id.as_str()));
        tasks.push((
            id.clone(),
            Task {
                id,
                scope: plan.scope,
                done,
            },
        ));
    }
    tasks.sort_by(|(left, _), (right, _)| left.cmp(right));
    Ok(tasks.into_iter().map(|(_, task)| task).collect())
}

/// The conflicted paths that need planning, in the order the trial merge gave.
///
/// Implements: rust-retry/conflict-reaction
pub(super) fn planning_paths(relative: &str, paths: &[String], tasks: &[Task]) -> Vec<String> {
    paths
        .iter()
        .filter(|path| !owned(relative, path, tasks))
        .cloned()
        .collect()
}

/// Picks the done tasks from the first owning task on, and the kept ones.
///
/// Implements: rust-retry/conflict-reaction
pub(super) fn pick(tasks: &[Task], paths: &[String]) -> Picked {
    let mut picked = Picked {
        reopened: Vec::new(),
        kept: Vec::new(),
    };
    let Some(first) = tasks.iter().position(|task| owns_any(&task.scope, paths)) else {
        return picked;
    };
    for (index, task) in tasks.iter().enumerate() {
        if !task.done {
            continue;
        }
        if index >= first {
            picked.reopened.push(task.id.to_string());
        } else {
            picked.kept.push(task.id.to_string());
        }
    }
    picked
}

/// Whether a task owns `path` and it lies outside the change folder.
///
/// Implements: rust-retry/conflict-reaction
fn owned(relative: &str, path: &str, tasks: &[Task]) -> bool {
    !is_at_or_under(relative, path)
        && tasks
            .iter()
            .any(|task| scope_covers_path(&task.scope, path))
}

/// Whether a scope covers any of `paths`.
///
/// Implements: rust-retry/conflict-reaction
fn owns_any(scope: &[String], paths: &[String]) -> bool {
    paths
        .iter()
        .any(|path| scope_covers_path(scope, path.as_str()))
}

/// Whether `path` is `prefix` itself or sits under it.
///
/// Implements: rust-retry/conflict-reaction
fn is_at_or_under(prefix: &str, path: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}
