//! Writing one archive verify run's log and `verify_ran` event.

use std::fs;
use std::path::Path;
use std::time::Duration;

use osq_core::event::{Envelope, Event, VerifyRanData, event_line};
use osq_kernel_config::Limits;
use osq_kernel_storage::append_line;

use crate::{excerpt, time};

/// The logs folder under a change's run folder.
const LOGS: &str = ".run/logs";

/// The events folder under a change's run folder.
const EVENTS: &str = ".run/events";

/// The ignore file that keeps a log out of version control.
const GITIGNORE: &str = ".gitignore";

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
    let log = write_log(change, target, run.output)?;
    append_event(change, target, command, run, &log, limits)?;
    Ok(log)
}

/// Writes the whole output to the next free log and gives its relative path.
///
/// Implements: rust-archive/archive-verify
fn write_log(change: &Path, target: &str, output: &str) -> std::io::Result<String> {
    let logs = change.join(LOGS);
    fs::create_dir_all(&logs)?;
    let gitignore = logs.join(GITIGNORE);
    if !gitignore.exists() {
        fs::write(&gitignore, "*\n")?;
    }
    let next = count_logs(&logs, target) + 1;
    let relative = format!("{LOGS}/{target}-{next}.log");
    fs::write(change.join(&relative), output)?;
    Ok(relative)
}

/// How many `<target>-<digits>.log` files the logs folder holds.
///
/// Implements: rust-archive/archive-verify
fn count_logs(logs: &Path, target: &str) -> usize {
    let Ok(entries) = fs::read_dir(logs) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| is_log(name, target))
        })
        .count()
}

/// Whether a file name is `<target>-<digits>.log`.
///
/// Implements: rust-archive/archive-verify
fn is_log(name: &str, target: &str) -> bool {
    name.strip_prefix(target)
        .and_then(|rest| rest.strip_prefix('-'))
        .and_then(|rest| rest.strip_suffix(".log"))
        .is_some_and(|digits| {
            !digits.is_empty() && digits.chars().all(|character| character.is_ascii_digit())
        })
}

/// Appends the `verify_ran` event for one run.
///
/// Implements: rust-archive/archive-verify
fn append_event(
    change: &Path,
    target: &str,
    command: &str,
    run: &Run<'_>,
    log: &str,
    limits: &Limits,
) -> std::io::Result<()> {
    let path = change.join(EVENTS).join(format!("{target}.jsonl"));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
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
    append_line(&path, &event_line(&envelope))
}
