//! The record a failed worktree archive write leaves behind.

use std::io;
use std::path::Path;

use osq_core::event::{Envelope, Event, RegressedData, RegressionReason};
use osq_kernel_storage::{ChangeState, EventStream, StateRecord};
use osq_kernel_vcs::VcsError;

use crate::time;

/// The detail a failed archive commit records: git's output, or the display
/// of every other version control error.
///
/// Implements: rust-archive/worktree-archive
pub(crate) fn detail(error: &VcsError) -> String {
    match error {
        VcsError::Failed { output, .. } => output.clone(),
        other => other.to_string(),
    }
}

/// Writes the `commit_failed` record a failed archive commit leaves behind.
///
/// # Errors
///
/// Returns the operating system's error for a folder, marker, open or append
/// that fails.
///
/// Implements: rust-archive/worktree-archive
pub(crate) fn record(archived: &Path, detail: &str) -> io::Result<()> {
    record_reason(archived, RegressionReason::CommitFailed, detail)
}

/// Writes the change's `regressed` marker and appends the `regressed` event
/// for `reason`.
///
/// # Errors
///
/// Returns the operating system's error for a folder, marker, open or append
/// that fails.
///
/// Implements: rust-archive/worktree-archive
/// Implements: rust-archive/archive-sync
pub(crate) fn record_reason(
    archived: &Path,
    reason: RegressionReason,
    detail: &str,
) -> io::Result<()> {
    let target = "change";
    let marker = format!("---\nreason: {}\n---\n{detail}\n", reason.as_str());
    let envelope = Envelope {
        timestamp: time::format_utc(time::now_ms()),
        event: Event::Regressed(data(reason, detail)),
    };
    ChangeState::at(archived).write_with_event(
        StateRecord::Regressed(target),
        &marker,
        EventStream::of(target),
        &envelope,
    )
}

/// The `regressed` payload for a failed archive write.
///
/// Implements: rust-archive/worktree-archive
/// Implements: rust-archive/archive-sync
fn data(reason: RegressionReason, detail: &str) -> RegressedData {
    RegressedData {
        task: Some("change".to_owned()),
        exit_code: None,
        duration: None,
        command: None,
        differing_paths: None,
        missing_paths: None,
        reason: Some(reason),
        attribution: None,
        recorded_hash: None,
        current_hash: None,
        recorded_resolver: None,
        current_resolver: None,
        output: Some(detail.to_owned()),
        timed_out: None,
        verification_passed: None,
    }
}
