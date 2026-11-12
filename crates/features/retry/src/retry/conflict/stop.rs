//! Recording the stops a conflict reaction gives.

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{
    Envelope, Event, RegressedData, RegressionReason, SyncStopReason, event_line,
};
use osq_kernel_storage::{append_line, write_durable};

use super::super::{args, text, time};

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
    write_regressed(change, reason, message)?;
    append_event(change, reason, message)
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

/// Writes `.run/regressed/change.md` for the stop.
///
/// Implements: rust-retry/conflict-reaction
fn write_regressed(
    change: &Path,
    reason: SyncStopReason,
    message: &str,
) -> Result<(), FeatureError> {
    let path = change.join(".run").join("regressed").join("change.md");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| write_error(&path, &error))?;
    }
    write_durable(
        &path,
        format!("---\nreason: {}\n---\n{message}\n", reason.as_str()).as_bytes(),
    )
    .map_err(|error| write_error(&path, &error))
}

/// Appends the stop's `regressed` event with the current time.
///
/// Implements: rust-retry/conflict-reaction
fn append_event(change: &Path, reason: SyncStopReason, message: &str) -> Result<(), FeatureError> {
    let path = change.join(".run").join("events").join("change.jsonl");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| write_error(&path, &error))?;
    }
    let envelope = Envelope {
        timestamp: time::format_utc(time::now_ms()),
        event: Event::Regressed(RegressedData {
            task: Some("change".to_owned()),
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
        }),
    };
    append_line(&path, &event_line(&envelope)).map_err(|error| write_error(&path, &error))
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

/// The failed error for a path that could not be written.
///
/// Implements: rust-retry/conflict-reaction
fn write_error(path: &Path, error: &std::io::Error) -> FeatureError {
    text::failed(format!("cannot write {}: {error}", path.display()))
}
