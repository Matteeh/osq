//! Writing the planner run's records and its event lines.

use std::io;
use std::path::Path;

use osq_core::event::{AutoSteerOutcome, Envelope, Event, Nullable, PlanRanData, PlanRunOutcome};
use osq_kernel_config::Config;
use osq_kernel_storage::{
    ChangeState, EventStream, PlanRunRecord, change_folder_seal, write_plan_run,
};

use super::time::format_utc;

/// Writes the `running` record with this process's pid.
///
/// # Errors
///
/// Returns a `Failed` error for command `plan` when the record cannot be
/// written.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn write_running(folder: &Path, now_ms: i64) -> Result<(), osq_core::FeatureError> {
    write_started(folder, now_ms, std::process::id())
}

/// Writes the `running` record with the started planner's pid.
///
/// # Errors
///
/// Returns a `Failed` error for command `plan` when the record cannot be
/// written.
///
/// Implements: rust-plan/plan-run-start
pub(crate) fn write_started(
    folder: &Path,
    now_ms: i64,
    pid: u32,
) -> Result<(), osq_core::FeatureError> {
    write(
        folder,
        &PlanRunRecord {
            outcome: AutoSteerOutcome::Running,
            changed: Vec::new(),
            at: format_utc(now_ms),
            pid: Some(pid),
            hash: None,
            detail: None,
        },
    )
}

/// Writes a finished record with the change folder's seal.
///
/// # Errors
///
/// Returns a `Failed` error for command `plan` when the seal or the record
/// cannot be written.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn write_finished(
    folder: &Path,
    outcome: AutoSteerOutcome,
    changed: &[String],
    now_ms: i64,
    output: Option<String>,
) -> Result<(), osq_core::FeatureError> {
    let seal = change_folder_seal(folder).map_err(failed)?;
    write(
        folder,
        &PlanRunRecord {
            outcome,
            changed: changed.to_vec(),
            at: format_utc(now_ms),
            pid: None,
            hash: Some(seal.as_str().to_owned()),
            detail: output,
        },
    )
}

/// Appends one harness event to the change folder's planner stream.
///
/// # Errors
///
/// Returns the error of creating the events folder or appending the line.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn append_planner(folder: &Path, event: Event, now_ms: i64) -> io::Result<()> {
    append_event(folder, EventStream::Planner, event, now_ms)
}

/// Appends the run's `plan_ran` event to the change folder's change stream.
///
/// # Errors
///
/// Returns a `Failed` error for command `plan` when the event cannot be
/// appended.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn append_plan_ran(
    folder: &Path,
    outcome: PlanRunOutcome,
    config: &Config,
    duration: u64,
    exit_code: Option<i32>,
    changed: &[String],
    output: Option<String>,
) -> Result<(), osq_core::FeatureError> {
    let event = Event::PlanRan(PlanRanData {
        outcome,
        harness: config.planner.harness.as_str().to_owned(),
        model: Nullable(config.planner.model.clone()),
        duration: duration.into(),
        exit_code: Nullable(exit_code.map(i64::from)),
        changed: changed.to_vec(),
        output,
    });
    append_event(folder, EventStream::Change, event, super::time::now_ms()).map_err(failed)
}

/// Writes one record through the storage kernel.
///
/// Implements: rust-plan/plan-run-worker
fn write(folder: &Path, record: &PlanRunRecord) -> Result<(), osq_core::FeatureError> {
    write_plan_run(folder, record).map_err(failed)
}

/// Appends one event line to a change folder's event stream.
///
/// Implements: rust-plan/plan-run-worker
fn append_event(
    folder: &Path,
    stream: EventStream<'_>,
    event: Event,
    now_ms: i64,
) -> io::Result<()> {
    let envelope = Envelope {
        timestamp: format_utc(now_ms),
        event,
    };
    ChangeState::at(folder).append_event(stream, &envelope)
}

/// Builds the `plan` command's failure error.
///
/// Implements: rust-plan/plan-run-worker
fn failed(error: impl std::fmt::Display) -> osq_core::FeatureError {
    osq_core::FeatureError::failed("plan", error.to_string())
}
