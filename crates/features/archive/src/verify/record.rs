//! Writing one archive verify run's log and `verify_ran` event.

use std::path::Path;
use std::time::Duration;

use osq_core::event::{Envelope, Event, VerifyRanData};
use osq_kernel_config::Limits;
use osq_kernel_storage::{ChangeState, EventStream};

use crate::{excerpt, time};

/// One run's exit code, output and duration.
pub(crate) struct Run<'a> {
    /// The command's exit code.
    pub(crate) exit_code: i32,
    /// The command's whole output.
    pub(crate) output: &'a str,
    /// How long the command took.
    pub(crate) duration: Duration,
}

/// The duration in seconds with two decimals, as TypeScript rounds it.
///
/// Implements: rust-archive/archive-verify
pub(super) fn seconds(duration: Duration) -> Option<serde_json::Number> {
    let rounded = (duration.as_secs_f64() * 100.0).round() / 100.0;
    serde_json::Number::from_f64(rounded)
}

/// Writes the run's log and appends its `verify_ran` event, giving the log path.
///
/// # Errors
///
/// Returns the operating system's error for a folder, log, ignore file or
/// event that cannot be written.
///
/// Implements: rust-archive/archive-verify
pub(crate) fn write(
    change: &Path,
    target: &str,
    command: &str,
    run: &Run<'_>,
    limits: &Limits,
) -> std::io::Result<String> {
    let state = ChangeState::at(change);
    let log = state.write_log(target, run.output)?;
    append_event(&state, target, command, run, &log, limits)?;
    Ok(log)
}

/// Appends the `verify_ran` event for one run.
///
/// Implements: rust-archive/archive-verify
fn append_event(
    state: &ChangeState,
    target: &str,
    command: &str,
    run: &Run<'_>,
    log: &str,
    limits: &Limits,
) -> std::io::Result<()> {
    let tail = excerpt::tail_verify_output(
        run.output,
        limits.marker_output_lines,
        limits.marker_line_chars,
    );
    let data = VerifyRanData {
        command: command.to_owned(),
        exit_code: Some(i64::from(run.exit_code)),
        duration: seconds(run.duration),
        log: Some(log.to_owned()),
        verify_command: None,
        output: (!tail.is_empty()).then_some(tail),
        phase: None,
        expected: None,
        mismatch: None,
        missing_paths: None,
        task: None,
    };
    let envelope = Envelope {
        timestamp: time::format_utc(time::now_ms()),
        event: Event::VerifyRan(data),
    };
    state.append_event(EventStream::of(target), &envelope)
}
