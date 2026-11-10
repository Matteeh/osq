//! Recording the lanes that failed since the last pass.

use std::fs;
use std::path::Path;

use osq_core::event::{Envelope, Event, LaneFailedData, event_line};
use osq_kernel_config::Timeouts;
use osq_kernel_storage::append_line;

use super::report::{LaneOutcome, LaneReport};
use super::time::format_utc;
use crate::pass_input::{PassChange, PassError};
use crate::reap::{ReapCheck, ReapedLock, StoppedGroup, reap_change};

/// The process table the loop checks a lock's holder against.
const PROC_ROOT: &str = "/proc";

/// One lock a change's reaping left for adoption.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AdoptableLock {
    /// The change folder's name.
    pub(crate) folder: String,
    /// The task whose lock was left for adoption.
    pub(crate) task: String,
}

/// Every lock and group a pass's reaping acted on, and the earliest deadline.
#[derive(Debug)]
pub(crate) struct ReapOutcome {
    /// The locks reaped, in listing order.
    pub(crate) reaped: Vec<ReapedLock>,
    /// The stray groups stopped, in listing order.
    pub(crate) stopped: Vec<StoppedGroup>,
    /// The locks left for adoption, in listing order.
    pub(crate) adoptable: Vec<AdoptableLock>,
    /// The earliest deadline of the locks kept, if any.
    pub(crate) deadline_ms: Option<i64>,
}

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

/// Reaps every change's stale running locks and stray groups, in listing
/// order, and gives the earlier deadline of the locks the changes keep.
///
/// # Errors
///
/// Returns [`PassError::Io`] when a lock, record or event file cannot be read
/// or written.
///
/// Implements: rust-loop/loop-pass
/// Implements: rust-loop/lock-reaping
pub(crate) fn reap_changes(
    changes: &[PassChange],
    lane_live: impl Fn(&PassChange) -> bool,
    timeouts: &Timeouts,
    now_ms: i64,
) -> Result<ReapOutcome, PassError> {
    let proc_root = Path::new(PROC_ROOT);
    let own_pid = std::process::id();
    let mut reaped = Vec::new();
    let mut stopped = Vec::new();
    let mut adoptable = Vec::new();
    let mut deadline_ms = None;
    for change in changes {
        let check = ReapCheck {
            proc_root,
            own_pid,
            lane_live: lane_live(change),
            stale: timeouts.stale_lock,
            grace: timeouts.harness_kill_grace,
            now_ms,
        };
        let result = reap_change(&change.path, &check)?;
        reaped.extend(result.reaped);
        stopped.extend(result.stopped);
        adoptable.extend(result.adoptable.into_iter().map(|task| AdoptableLock {
            folder: change.folder.clone(),
            task,
        }));
        deadline_ms = earlier_deadline(deadline_ms, result.deadline_ms);
    }
    Ok(ReapOutcome {
        reaped,
        stopped,
        adoptable,
        deadline_ms,
    })
}

/// Gives the earlier of two optional deadlines, or the one that exists.
///
/// Implements: rust-loop/loop-pass
pub(crate) fn earlier_deadline(left: Option<i64>, right: Option<i64>) -> Option<i64> {
    left.into_iter().chain(right).min()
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
    append_line(file, &event_line(&envelope)).map_err(|error| io_error(file, &error))
}

/// Builds an I/O error for a file.
fn io_error(file: &Path, error: &std::io::Error) -> PassError {
    PassError::Io {
        file: file.to_path_buf(),
        message: error.to_string(),
    }
}
