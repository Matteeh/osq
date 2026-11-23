//! Refusing approval while a planner is running for the change.
//!
//! Implements: rust-approve/live-planner-refusal

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::AutoSteerOutcome;
use osq_kernel_storage::read_plan_run;

/// Refuses the change while `read_plan_run` gives a `running` record.
///
/// # Errors
///
/// Returns a `Failed` error with the command `approve` and TypeScript's
/// message when the planner that started the change still runs.
///
/// Implements: rust-approve/live-planner-refusal
pub(crate) fn refuse(folder: &Path, name: &str, proc_root: &Path) -> Result<(), FeatureError> {
    let Some(record) = read_plan_run(folder, proc_root) else {
        return Ok(());
    };
    if record.outcome != AutoSteerOutcome::Running {
        return Ok(());
    }
    Err(FeatureError::failed(
        "approve",
        format!(
            "a planner is running for {name} since {}; approve after it finishes",
            minute(&record.at)
        ),
    ))
}

/// Writes an ISO timestamp as `YYYY-MM-DD HH:MM UTC`.
///
/// Implements: rust-approve/live-planner-refusal
fn minute(at: &str) -> String {
    format!("{} {} UTC", &at[..10], &at[11..16])
}
