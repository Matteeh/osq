//! Reading a change folder's reject markers through storage, never its event streams.

use std::fs;
use std::path::Path;

use osq_kernel_storage::{ChangeState, StateRecord};

/// The marker facts refusal and eligibility read from one change folder.
pub(crate) struct Markers {
    /// Whether the change has a non-blank approval record.
    pub(crate) approved: bool,
    /// Whether the change has any running task.
    pub(crate) running: bool,
    /// Whether the change is failed as TypeScript's `deriveSpecState` gives.
    pub(crate) failed: bool,
}

/// Reads one change folder's marker facts.
///
/// Implements: rust-approve/reject-refusals
/// Implements: rust-approve/reject-eligibility
pub(crate) fn read(folder: &Path) -> Markers {
    let state = ChangeState::at(folder);
    let approved = state
        .read(StateRecord::Approval)
        .is_some_and(|text| !text.trim().is_empty());
    let running = !state.running_tasks().is_empty();
    let failed = failed(&state, folder);
    Markers {
        approved,
        running,
        failed,
    }
}

/// Whether the change has failed as TypeScript's `deriveSpecState` gives.
fn failed(state: &ChangeState, folder: &Path) -> bool {
    if state.has(StateRecord::Regressed("change")) {
        return true;
    }
    let Ok(entries) = fs::read_dir(folder.join("tasks")) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let Ok(name) = entry.file_name().into_string() else {
            return false;
        };
        let Some(task) = name.strip_suffix(".md") else {
            return false;
        };
        state.has(StateRecord::Regressed(task))
            || (state.has(StateRecord::Dead(task)) && !state.has(StateRecord::Done(task)))
    })
}
