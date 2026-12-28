//! The marker and `regressed` event a red archive verify leaves behind.

use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use osq_core::event::{Envelope, Event, RegressedData, RegressionReason, event_line};
use osq_kernel_config::Limits;
use osq_kernel_storage::{append_line, write_durable};

use crate::time;

use super::excerpt;
use super::record;

/// The regressed folder under a change's run folder.
const REGRESSED: &str = ".run/regressed";

/// The events folder under a change's run folder.
const EVENTS: &str = ".run/events";

/// One red run: its command, exit code, output, log and duration.
pub(crate) struct Red<'a> {
    /// The target the run belongs to, a task id or `change`.
    pub(crate) target: &'a str,
    /// The command that ran.
    pub(crate) command: &'a str,
    /// The command's exit code.
    pub(crate) exit_code: i32,
    /// The command's whole output.
    pub(crate) output: &'a str,
    /// The change-folder-relative log of the output.
    pub(crate) log: &'a str,
    /// How long the command took.
    pub(crate) duration: Duration,
}

/// One command that names paths the tree does not hold.
pub(crate) struct Missing<'a> {
    /// The target the command belongs to, a task id or `change`.
    pub(crate) target: &'a str,
    /// The command that was not run.
    pub(crate) command: &'a str,
    /// The paths the command names that do not exist.
    pub(crate) paths: &'a [String],
}

/// Writes the `verify_red` marker and appends its `regressed` event.
///
/// # Errors
///
/// Returns the operating system's error for a folder, marker or event that
/// cannot be written.
///
/// Implements: rust-archive/archive-verify
pub(crate) fn write(change: &Path, run: &Red<'_>, limits: &Limits) -> io::Result<()> {
    let marker = marker(run, limits);
    write_marker(
        &change.join(REGRESSED).join(format!("{}.md", run.target)),
        &marker,
    )?;
    append_event(change, run.target, data(run))
}

/// Writes the `verify_path_missing` marker and appends its `regressed` event.
///
/// # Errors
///
/// Returns the operating system's error for a folder, marker or event that
/// cannot be written.
///
/// Implements: rust-archive/missing-verify-paths
pub(crate) fn write_missing(change: &Path, run: &Missing<'_>) -> io::Result<()> {
    let marker = missing_marker(run);
    write_marker(
        &change.join(REGRESSED).join(format!("{}.md", run.target)),
        &marker,
    )?;
    append_event(change, run.target, missing_data(run))
}

/// The marker text for a red archive verify run.
///
/// Implements: rust-archive/archive-verify
fn marker(run: &Red<'_>, limits: &Limits) -> String {
    let command = serde_json::to_string(run.command).unwrap_or_else(|_| "\"\"".to_owned());
    let excerpt = excerpt::excerpt_verify_output(
        run.output,
        run.log,
        limits.marker_output_lines,
        limits.marker_line_chars,
    );
    format!(
        "---\nreason: verify_red\ncommand: {command}\nexit_code: {}\n---\n{}\n{excerpt}\n",
        run.exit_code,
        label(run.target)
    )
}

/// The sentence that names what failed at archive time.
///
/// Implements: rust-archive/archive-verify
fn label(target: &str) -> String {
    if target == "change" {
        "Archive-time change-level verification failed.".to_owned()
    } else {
        format!("Archive-time task {target} verification failed.")
    }
}

/// The marker text for a command that named missing paths.
///
/// Implements: rust-archive/missing-verify-paths
fn missing_marker(run: &Missing<'_>) -> String {
    let command = serde_json::to_string(run.command).unwrap_or_else(|_| "\"\"".to_owned());
    let mut marker = format!(
        "---\nreason: verify_path_missing\ncommand: {command}\n---\n{}\n",
        missing_label(run.target)
    );
    for path in run.paths {
        marker.push_str("- ");
        marker.push_str(path);
        marker.push('\n');
    }
    marker
}

/// The sentence that says the command was not run.
///
/// Implements: rust-archive/missing-verify-paths
fn missing_label(target: &str) -> String {
    if target == "change" {
        "Archive-time change-level verification not run; verify names paths that do not exist:"
            .to_owned()
    } else {
        format!(
            "Archive-time task {target} verification not run; verify names paths that do not exist:"
        )
    }
}

/// Writes one marker, creating its folder.
///
/// Implements: rust-archive/archive-verify
fn write_marker(path: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    write_durable(path, text.as_bytes())
}

/// Appends one `regressed` event for a target.
///
/// Implements: rust-archive/archive-verify
/// Implements: rust-archive/missing-verify-paths
fn append_event(change: &Path, target: &str, data: RegressedData) -> io::Result<()> {
    let path = change.join(EVENTS).join(format!("{target}.jsonl"));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let envelope = Envelope {
        timestamp: time::format_utc(time::now_ms()),
        event: Event::Regressed(data),
    };
    append_line(&path, &event_line(&envelope))
}

/// The `regressed` payload for a red archive verify run.
///
/// Implements: rust-archive/archive-verify
fn data(run: &Red<'_>) -> RegressedData {
    RegressedData {
        task: Some(run.target.to_owned()),
        exit_code: Some(i64::from(run.exit_code)),
        duration: record::seconds(run.duration),
        command: Some(run.command.to_owned()),
        differing_paths: None,
        missing_paths: None,
        reason: Some(RegressionReason::VerifyRed),
        attribution: None,
        recorded_hash: None,
        current_hash: None,
        recorded_resolver: None,
        current_resolver: None,
        output: None,
        timed_out: None,
        verification_passed: None,
    }
}

/// The `regressed` payload for a command that named missing paths.
///
/// Implements: rust-archive/missing-verify-paths
fn missing_data(run: &Missing<'_>) -> RegressedData {
    RegressedData {
        task: Some(run.target.to_owned()),
        exit_code: None,
        duration: None,
        command: Some(run.command.to_owned()),
        differing_paths: None,
        missing_paths: Some(run.paths.to_vec()),
        reason: Some(RegressionReason::VerifyPathMissing),
        attribution: None,
        recorded_hash: None,
        current_hash: None,
        recorded_resolver: None,
        current_resolver: None,
        output: None,
        timed_out: None,
        verification_passed: None,
    }
}
