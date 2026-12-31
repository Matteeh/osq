//! The stop value and the record a land commits on the change's branch.

use std::path::Path;

use osq_core::event::{Envelope, Event, RegressedData, RegressionReason, SyncStopReason};
use osq_kernel_storage::{ChangeState, EventStream, StateRecord};
use osq_kernel_vcs::{GitVcs, Vcs, VcsError};

use super::{text, time};

/// Why a sync stopped, with the message the land fails with.
#[derive(Debug)]
pub(crate) struct Stop {
    /// The stop's reason.
    pub(crate) reason: SyncStopReason,
    /// The message the land fails with.
    pub(crate) message: String,
    /// The conflicted paths a conflict stop names, in merge order.
    pub(crate) conflicts: Vec<String>,
}

impl Stop {
    /// Builds a stop with one reason and message.
    ///
    /// Implements: rust-land/land-sync
    pub(crate) fn new(reason: SyncStopReason, message: impl Into<String>) -> Self {
        Self {
            reason,
            message: message.into(),
            conflicts: Vec::new(),
        }
    }

    /// Builds a stop that names the conflicted paths it blocks on.
    ///
    /// Implements: rust-land/land-sync
    pub(crate) fn conflicting(
        reason: SyncStopReason,
        message: impl Into<String>,
        conflicts: Vec<String>,
    ) -> Self {
        Self {
            reason,
            message: message.into(),
            conflicts,
        }
    }

    /// Builds a `sync_failed` stop from a git error.
    ///
    /// Implements: rust-land/land-sync
    pub(crate) fn vcs(error: &VcsError) -> Self {
        Self::new(SyncStopReason::SyncFailed, error.to_string())
    }

    /// Builds a `sync_failed` stop from a message.
    ///
    /// Implements: rust-land/land-sync
    pub(crate) fn failed(message: impl Into<String>) -> Self {
        Self::new(SyncStopReason::SyncFailed, message)
    }
}

/// Whether a stop with this reason is committed as the land stop record.
///
/// Implements: rust-land/land-stop-record
pub(crate) fn records(reason: SyncStopReason) -> bool {
    matches!(
        reason,
        SyncStopReason::SyncConflict
            | SyncStopReason::RequirementChanged
            | SyncStopReason::SyncVerifyRed
    )
}

/// Writes the marker and event, then commits exactly those two paths.
///
/// # Errors
///
/// Returns `osq could not record the stop: <display>` after putting both files
/// back and staging them when the commit fails.
///
/// Implements: rust-land/land-stop-record
pub(crate) fn record(
    vcs: &GitVcs,
    archived: &Path,
    folder: &str,
    author: &str,
    stop: &Stop,
) -> Result<(), String> {
    let state = ChangeState::at(archived);
    let marker = StateRecord::Regressed("change");
    let copy = state.copy(&[marker], &[EventStream::Change]);
    let envelope = Envelope {
        timestamp: time::format_utc(time::now_ms()),
        event: Event::Regressed(data(stop)),
    };
    state
        .write_with_event(marker, &marker_text(stop), EventStream::Change, &envelope)
        .map_err(|error| format!("osq could not record the stop: {error}"))?;
    let message = format!("osq: {} land stopped", text::change_id(folder));
    let base = format!("openspec/changes/archive/{folder}");
    let paths = [marker.path_in(&base), EventStream::Change.path_in(&base)];
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    if let Err(error) = vcs.commit(&refs, &message, author) {
        state.put_back(&copy);
        let _ = vcs.stage(&refs);
        return Err(format!("osq could not record the stop: {error}"));
    }
    Ok(())
}

/// The marker text for the stop.
///
/// Implements: rust-land/land-stop-record
/// Implements: rust-storage/marker-writes
fn marker_text(stop: &Stop) -> String {
    format!(
        "---\nreason: {}\n---\n{}\n",
        reason_name(stop.reason),
        stop.message
    )
}

/// The `regressed` payload for the stop.
///
/// Implements: rust-land/land-stop-record
fn data(stop: &Stop) -> RegressedData {
    RegressedData {
        task: Some("change".to_owned()),
        exit_code: None,
        duration: None,
        command: None,
        differing_paths: None,
        missing_paths: None,
        reason: Some(regression(stop.reason)),
        attribution: None,
        recorded_hash: None,
        current_hash: None,
        recorded_resolver: None,
        current_resolver: None,
        output: Some(stop.message.clone()),
        timed_out: None,
        verification_passed: None,
    }
}

/// The regression reason that carries a sync stop reason.
///
/// Implements: rust-land/land-stop-record
fn regression(reason: SyncStopReason) -> RegressionReason {
    match reason {
        SyncStopReason::SyncConflict => RegressionReason::SyncConflict,
        SyncStopReason::RequirementChanged => RegressionReason::RequirementChanged,
        SyncStopReason::SyncVerifyRed => RegressionReason::SyncVerifyRed,
        SyncStopReason::SyncFailed => RegressionReason::SyncFailed,
    }
}

/// The stop reason's string as the marker writes it.
///
/// Implements: rust-land/land-stop-record
fn reason_name(reason: SyncStopReason) -> &'static str {
    reason.as_str()
}

#[cfg(test)]
mod tests {
    use osq_core::event::SyncStopReason;

    /// Proves only the stopping reasons are committed as a stop record.
    ///
    /// Covers: rust-land/a-code-conflict-is-recorded
    #[test]
    fn records_only_the_stopping_reasons() {
        assert!(super::records(SyncStopReason::SyncConflict));
        assert!(super::records(SyncStopReason::RequirementChanged));
        assert!(super::records(SyncStopReason::SyncVerifyRed));
        assert!(!super::records(SyncStopReason::SyncFailed));
    }
}
