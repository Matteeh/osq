//! The task rows of one change document.
//!
//! Implements: rust-show/change-document-tasks

use std::path::Path;

use osq_core::TaskStatus;
use osq_kernel_specs::resolved_scope;
use osq_kernel_storage::{read_measured_ms, read_running_lock, read_task_history, timestamp_text};

use crate::archived::Row;
use crate::json::{Value, recertification_value, task_status};
use crate::model::{Change, Marker, Task};

use super::value::{optional_number, optional_string, signed, unsigned};

/// The task array of one change.
/// Implements: rust-show/change-document-tasks
pub(super) fn array(root: &Path, change: &Change, now_ms: i64) -> Value {
    let rows = crate::archived::recertification_rows(change);
    Value::Array(
        change
            .tasks
            .iter()
            .map(|task| one(root, change, task, &rows, now_ms))
            .collect(),
    )
}

/// One task object with its records and recertifications.
/// Implements: rust-show/change-document-tasks
fn one(root: &Path, change: &Change, task: &Task, rows: &[Row], now_ms: i64) -> Value {
    let history = read_task_history(&change.path, &task.number);
    let cost = (history.cost_reported_attempts > 0).then(|| history.costs.iter().sum::<f64>());
    let duration = read_measured_ms(&change.path, &task.number).map(|ms| signed(ms) / 1000.0);
    let (running_start, elapsed) = running(&change.path, task, now_ms);
    Value::object(vec![
        ("taskNumber", Value::string(task.number.clone())),
        ("title", Value::string(task.title.clone())),
        ("declaredScope", Value::strings(&task.scope)),
        ("resolvedScope", scope_value(root, &task.scope)),
        ("acceptance", Value::strings(&task.acceptance)),
        ("verify", Value::string(task.verify.clone())),
        ("state", Value::string(task_status(task.status))),
        ("attempts", Value::number(unsigned(history.attempts))),
        ("reason", optional_string(reason(task))),
        ("runningStart", optional_string(running_start.as_deref())),
        (
            "runningElapsedSeconds",
            optional_number(elapsed.map(signed)),
        ),
        ("duration", optional_number(duration)),
        ("cost", optional_number(cost)),
        ("costCoverage", coverage(&history)),
        ("recertifications", recertifications(task, rows)),
        ("result", optional_string(task.result.as_deref())),
    ])
}

/// The attempts reporting a cost and the total attempts.
/// Implements: rust-show/change-document-tasks
fn coverage(history: &osq_kernel_storage::TaskHistory) -> Value {
    Value::object(vec![
        (
            "reported",
            Value::number(unsigned(history.cost_reported_attempts)),
        ),
        ("total", Value::number(unsigned(history.attempts))),
    ])
}

/// The dead marker's reason, else the regressed marker's, else none.
/// Implements: rust-show/change-document-tasks
fn reason(task: &Task) -> Option<&str> {
    marker_reason(task.dead.as_ref()).or_else(|| marker_reason(task.regressed.as_ref()))
}

/// A marker's non-empty reason text.
fn marker_reason(marker: Option<&Marker>) -> Option<&str> {
    marker
        .map(|marker| marker.reason.as_str())
        .filter(|reason| !reason.is_empty())
}

/// The files the declared scope resolves to under the project root.
/// Implements: rust-show/change-document-tasks
fn scope_value(root: &Path, scope: &[String]) -> Value {
    Value::Array(
        resolved_scope(root, scope)
            .into_iter()
            .map(|relative| {
                let absolute = root.join(&relative);
                let absolute_value = absolute
                    .is_file()
                    .then(|| Value::string(absolute.to_string_lossy().into_owned()));
                Value::object(vec![
                    ("relativePath", Value::string(relative)),
                    ("absolutePath", absolute_value.unwrap_or(Value::Null)),
                ])
            })
            .collect(),
    )
}

/// The running task's lock time and elapsed whole seconds.
/// Implements: rust-show/change-document-tasks
fn running(folder: &Path, task: &Task, now_ms: i64) -> (Option<String>, Option<i64>) {
    if task.status != TaskStatus::Running {
        return (None, None);
    }
    let Some(lock) = read_running_lock(folder, &task.number) else {
        return (None, None);
    };
    let start = timestamp_text(lock.started_at_ms);
    let elapsed = elapsed_seconds(now_ms, lock.started_at_ms);
    (Some(start), Some(elapsed))
}

/// The whole seconds from a lock's start to now, rounded half up, never below 0.
fn elapsed_seconds(now_ms: i64, start_ms: i64) -> i64 {
    let delta = i128::from(now_ms) - i128::from(start_ms);
    let positive = u128::try_from(delta).unwrap_or(0);
    let rounded = (positive + 500) / 1000;
    i64::try_from(rounded).unwrap_or(i64::MAX)
}

/// The task's recertification rows, each with its human actor.
/// Implements: rust-show/change-document-tasks
fn recertifications(task: &Task, rows: &[Row]) -> Value {
    Value::Array(
        rows.iter()
            .filter(|row| row.task == task.number)
            .map(with_actor)
            .collect(),
    )
}

/// One recertification row with its actor added.
fn with_actor(row: &Row) -> Value {
    let mut value = recertification_value(row);
    if let Value::Object(fields) = &mut value {
        fields.push(("actor".to_owned(), Value::string("human")));
    }
    value
}
