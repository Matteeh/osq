//! Refusing a target that a watcher is still running, or left running.

use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_storage::{ChangeState, StateRecord};

use super::args::CHANGE;
use super::text;

/// Refuses a running target, naming a pid no process holds.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when any task of a
/// `change` target runs, or when the task's running record exists.
///
/// Implements: rust-retry/retry-refusals
pub(crate) fn check(folder: &Path, id: &str, target: &str) -> Result<(), FeatureError> {
    let state = ChangeState::at(folder);
    if target == CHANGE {
        return if state.running_tasks().is_empty() {
            Ok(())
        } else {
            Err(text::change_running(id))
        };
    }
    if !state.has(StateRecord::Running(target)) {
        return Ok(());
    }
    match state.task_pid(target) {
        Some(pid) if !is_running(pid) => Err(text::task_left_running(id, target, pid)),
        _ => Err(text::task_running(target)),
    }
}

/// Whether a positive pid still has a process entry.
///
/// Implements: rust-retry/retry-refusals
fn is_running(pid: i64) -> bool {
    let Ok(pid) = u32::try_from(pid) else {
        return false;
    };
    Path::new("/proc").join(pid.to_string()).exists()
}
