//! Recording a change halt in its osq worktree: its marker, its event and the
//! failed ending that names it.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{Event, RegressedData, RegressionReason};
use osq_kernel_config::Config;
use osq_kernel_storage::{EventStream, StateRecord};

use super::{events, output, text};

/// Writes `.run/regressed/change.md` and appends the `change` stream's
/// `regressed` event, both with the tail `output::tail_verify_output` keeps.
///
/// # Errors
///
/// Returns a `Failed` error with the command `run` when the marker or the event
/// cannot be written.
///
/// Implements: rust-run/worktree-halt
pub(crate) fn record(
    folder: &Path,
    reason: RegressionReason,
    detail: &str,
    config: &Config,
) -> Result<(), FeatureError> {
    let kept = output::tail_verify_output(
        detail,
        config.limits.marker_output_lines,
        config.limits.marker_line_chars,
    );
    let marker = format!("---\nreason: {}\n---\n{kept}\n", reason.as_str());
    let event = Event::Regressed(RegressedData {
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
        output: Some(kept),
        timed_out: None,
        verification_passed: None,
    });
    events::append_with(
        folder,
        StateRecord::Regressed("change"),
        &marker,
        EventStream::Change,
        event,
    )
}

/// The failed ending a worktree check gives a halt it raised itself.
///
/// Implements: rust-run/worktree-halt
pub(crate) fn failure(folder: &str, reason: RegressionReason) -> FeatureError {
    FeatureError::failed("run", text::halted(folder, reason.as_str()))
}
