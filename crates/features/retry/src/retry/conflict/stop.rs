//! Recording the stops a conflict reaction gives.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{Envelope, Event, RegressedData, RegressionReason, SyncStopReason};
use osq_kernel_storage::{ChangeState, EventStream, StateRecord};

use super::super::{args, record as records, time};

/// Records the planning stop for the conflicted paths no task owns.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when either file cannot be
/// written.
///
/// Implements: rust-retry/conflict-reaction
pub(super) fn planning(
    change: &Path,
    folder: &str,
    paths: &[String],
    default: &str,
) -> Result<(), FeatureError> {
    record(
        change,
        SyncStopReason::SyncConflict,
        &message(folder, paths, default),
    )
}

/// Records the stop marker and its `regressed` event.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when either file cannot be
/// written.
///
/// Implements: rust-retry/conflict-reaction
pub(super) fn record(
    change: &Path,
    reason: SyncStopReason,
    message: &str,
) -> Result<(), FeatureError> {
    let marker = StateRecord::Regressed(args::CHANGE);
    let content = format!("---\nreason: {}\n---\n{message}\n", reason.as_str());
    let envelope = Envelope {
        timestamp: time::format_utc(time::now_ms()),
        event: stop_event(reason, message),
    };
    ChangeState::at(change)
        .write_with_event(marker, &content, EventStream::Change, &envelope)
        .map_err(|error| records::write_error(&change.join(marker.path()), &error))
}

/// The stop message for the conflicted paths that need planning.
///
/// Implements: rust-retry/conflict-reaction
fn message(folder: &str, paths: &[String], default: &str) -> String {
    format!(
        "{folder}: {} conflict with {default}, and no task's scope holds them; run osq plan {} so a task owns each file, then approve the revised plan",
        paths.join(", "),
        args::id(folder)
    )
}

/// The `regressed` event a sync stop records.
///
/// Implements: rust-retry/conflict-reaction
fn stop_event(reason: SyncStopReason, message: &str) -> Event {
    Event::Regressed(RegressedData {
        task: Some(args::CHANGE.to_owned()),
        exit_code: None,
        duration: None,
        command: None,
        differing_paths: None,
        missing_paths: None,
        reason: Some(regression(reason)),
        attribution: None,
        recorded_hash: None,
        current_hash: None,
        recorded_resolver: None,
        current_resolver: None,
        output: Some(message.to_owned()),
        timed_out: None,
        verification_passed: None,
    })
}

/// The regression reason that carries a sync stop reason.
///
/// Implements: rust-retry/conflict-reaction
fn regression(reason: SyncStopReason) -> RegressionReason {
    RegressionReason::ALL
        .into_iter()
        .find(|candidate| candidate.as_str() == reason.as_str())
        .expect("every sync stop reason names a regression reason")
}
