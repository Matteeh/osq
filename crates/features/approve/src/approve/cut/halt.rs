//! Writing a stacked approval's halt: its marker, its event and its tail.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{Envelope, Event, RegressedData, RegressionReason};
use osq_kernel_config::Config;
use osq_kernel_storage::{ChangeState, EventStream, StateRecord};

use crate::reject::time;

/// Writes the change's regressed record and appends the change stream's
/// `regressed` event, both with the tail the config's limits keep.
///
/// # Errors
///
/// Returns a `Failed` error with the command `approve` when the record or the
/// event cannot be written.
///
/// Implements: rust-approve/stacked-cut
/// Implements: rust-storage/marker-writes
pub(super) fn record(
    folder: &Path,
    reason: RegressionReason,
    detail: &str,
    config: &Config,
) -> Result<(), FeatureError> {
    let kept = tail(
        detail,
        config.limits.marker_output_lines,
        config.limits.marker_line_chars,
    );
    let content = format!("---\nreason: {}\n---\n{kept}\n", reason.as_str());
    let envelope = Envelope {
        timestamp: time::now(),
        event: Event::Regressed(RegressedData {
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
        }),
    };
    let path = folder.join(StateRecord::Regressed("change").path());
    ChangeState::at(folder)
        .write_with_event(
            StateRecord::Regressed("change"),
            &content,
            EventStream::Change,
            &envelope,
        )
        .map_err(|error| failed(&path, &error))
}

/// The recorded detail, trimmed to the limits, as `tailVerifyOutput` keeps it.
fn tail(output: &str, max_lines: u64, max_chars: u64) -> String {
    let trimmed = output.trim_end();
    if trimmed.is_empty() {
        return String::new();
    }
    let lines: Vec<&str> = trimmed.split('\n').collect();
    let max_lines = usize::try_from(max_lines).unwrap_or(usize::MAX);
    let max_chars = usize::try_from(max_chars).unwrap_or(usize::MAX);
    let within = lines.len() <= max_lines && lines.iter().all(|line| length(line) <= max_chars);
    if within {
        return output.to_owned();
    }
    let start = lines.len().saturating_sub(max_lines);
    kept(&lines[start..], max_chars)
}

/// Joins lines, each cut to `max_chars`, with newlines.
fn kept(lines: &[&str], max_chars: usize) -> String {
    lines
        .iter()
        .map(|line| cut(line, max_chars))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The number of characters in one line.
fn length(line: &str) -> usize {
    line.chars().count()
}

/// Keeps the first `max_chars` characters and counts the rest after them.
fn cut(line: &str, max_chars: usize) -> String {
    if length(line) <= max_chars {
        return line.to_owned();
    }
    let kept: String = line.chars().take(max_chars).collect();
    let rest = length(line) - max_chars;
    format!("{kept}… ({rest} more characters)")
}

/// Builds the failed error for a halt file that could not be written.
fn failed(path: &Path, error: &std::io::Error) -> FeatureError {
    FeatureError::failed(
        "approve",
        format!("cannot write {}: {error}", path.display()),
    )
}
