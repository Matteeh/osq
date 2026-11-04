//! Recording the lanes that failed since the last pass.

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::Path;

use osq_core::event::{Envelope, Event, LaneFailedData, event_line};

use super::report::{LaneOutcome, LaneReport};
use super::time::format_utc;
use crate::pass_input::{PassChange, PassError};

/// Appends one `lane_failed` event for each report that failed.
///
/// # Errors
///
/// Returns [`PassError::Io`] when a change's event file cannot be written.
///
/// Implements: rust-loop/loop-pass
pub(crate) fn record_lane_failures(
    changes: &[PassChange],
    lanes: &[LaneReport],
    now_ms: i64,
) -> Result<(), PassError> {
    for lane in lanes {
        let LaneOutcome::Failed(message) = &lane.outcome else {
            continue;
        };
        let Some(change) = changes.iter().find(|change| change.folder == lane.folder) else {
            continue;
        };
        let file = change.path.join(".run").join("events").join("change.jsonl");
        append_lane_failed(&file, message, now_ms)?;
    }
    Ok(())
}

/// Appends one `lane_failed` line to a change's event file.
fn append_lane_failed(file: &Path, message: &str, now_ms: i64) -> Result<(), PassError> {
    let envelope = Envelope {
        timestamp: format_utc(now_ms),
        event: Event::LaneFailed(LaneFailedData {
            message: message.to_owned(),
        }),
    };
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|error| io_error(file, &error))?;
    }
    let mut handle = OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .map_err(|error| io_error(file, &error))?;
    writeln!(handle, "{}", event_line(&envelope)).map_err(|error| io_error(file, &error))
}

/// Builds an I/O error for a file.
fn io_error(file: &Path, error: &std::io::Error) -> PassError {
    PassError::Io {
        file: file.to_path_buf(),
        message: error.to_string(),
    }
}
