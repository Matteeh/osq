//! Stopping a recorded process group with `TERM` and, after the grace, `KILL`.

use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use super::record::{ProcessRecord, process_ended, process_record_alive};
use super::runner::signal_group;

/// How long the stop waits between two checks of the record.
const CHECK_INTERVAL: Duration = Duration::from_millis(50);

/// What stopping one recorded process group did.
///
/// Implements: rust-harnesses/process-group-stop
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupStop {
    /// The record named no live process, so nothing was signalled.
    Gone,
    /// The group ended within the grace after `TERM`.
    Ended,
    /// The group outlived the grace and was sent `KILL`.
    Killed,
}

/// Stops the process group one record names, giving what the stop did.
///
/// A record whose process is gone is left alone. Otherwise the group is asked
/// to stop with `TERM` and the record is checked every 50 milliseconds until
/// its process has ended or `grace` has passed. A process that ended within the
/// grace gives [`GroupStop::Ended`]; a group still alive then is killed with
/// `KILL` and gives [`GroupStop::Killed`].
///
/// Implements: rust-harnesses/process-group-stop
#[must_use]
pub fn stop_process_group(proc_root: &Path, record: &ProcessRecord, grace: Duration) -> GroupStop {
    if !process_record_alive(proc_root, record) {
        return GroupStop::Gone;
    }
    signal_group(record.pgid, "TERM");
    let deadline = Instant::now() + grace;
    loop {
        if process_ended(proc_root, record) {
            return GroupStop::Ended;
        }
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        sleep(CHECK_INTERVAL.min(deadline.saturating_duration_since(now)));
    }
    signal_group(record.pgid, "KILL");
    GroupStop::Killed
}
