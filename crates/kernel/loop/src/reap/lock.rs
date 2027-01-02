//! Reading a change's running locks, deciding which to reap, and appending
//! one event per reaped lock.

use std::fs;
use std::path::Path;
use std::time::Duration;

use osq_core::event::{DeadReason, Envelope, Event, LockReapedData, StrayStoppedData};
use osq_core::parse_event_line;
use osq_kernel_storage::{ChangeState, EventStream, StateRecord};

use super::time;
use super::{ReapCheck, ReapedLock};
use crate::pass_input::{PassError, append};

/// The lock's file suffix.
const LOCK_SUFFIX: &str = "pid";

/// One running lock file, read or treated as unreadable.
pub(super) struct LockFile {
    /// The task the lock file names.
    pub(super) task: String,
    /// The pid the lock records, or zero when it did not read.
    pub(super) pid: u32,
    /// When the run started, or the file's modified time when it did not read.
    pub(super) started_at: i64,
    /// Whether the file held the object rust-run writes.
    pub(super) readable: bool,
}

/// Reads every lock of a change, in name order.
pub(super) fn read_locks(change: &Path) -> Result<Vec<LockFile>, PassError> {
    reject_running_folder(change)?;
    let locks = ChangeState::at(change).task_locks()?;
    Ok(locks
        .into_iter()
        .map(|lock| LockFile {
            task: lock.task,
            pid: lock.holder.map_or(0, |holder| holder.pid),
            started_at: lock.started_at,
            readable: lock.holder.is_some(),
        })
        .collect())
}

/// Fails when a running record is a folder, as reading it would.
fn reject_running_folder(change: &Path) -> Result<(), PassError> {
    let record = change.join(StateRecord::Running("").path());
    let Some(folder) = record.parent() else {
        return Ok(());
    };
    let Ok(entries) = fs::read_dir(folder) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_lock = path
            .extension()
            .is_some_and(|extension| extension == LOCK_SUFFIX);
        if path.is_dir()
            && is_lock
            && let Err(error) = fs::read_to_string(&path)
        {
            return Err(PassError::Io {
                file: path,
                message: error.to_string(),
            });
        }
    }
    Ok(())
}

/// Gives the duration in whole milliseconds, saturating at `i64::MAX`.
pub(super) fn stale_ms(stale: Duration) -> i64 {
    i64::try_from(stale.as_millis()).unwrap_or(i64::MAX)
}

/// Whether a live lane of this loop holds the lock. The lane ends its task
/// itself, by a clock that stands still while the machine sleeps.
pub(super) fn held_by_live_lane(lock: &LockFile, check: &ReapCheck<'_>) -> bool {
    lock.readable && lock.pid == check.own_pid && check.lane_live
}

/// Why a lock is reaped, or none when a live lane holds it, or when its
/// holder is live and it is fresh.
pub(super) fn reason(lock: &LockFile, check: &ReapCheck<'_>) -> Option<DeadReason> {
    if held_by_live_lane(lock, check) {
        return None;
    }
    let age = i128::from(check.now_ms) - i128::from(lock.started_at);
    if age > i128::from(stale_ms(check.stale)) {
        return Some(DeadReason::Timeout);
    }
    if !lock.readable {
        return None;
    }
    let own = lock.pid == check.own_pid;
    if own || !check.proc_root.join(lock.pid.to_string()).exists() {
        return Some(DeadReason::Crashed);
    }
    None
}

/// Appends one `lock_reaped` line unless the event file already holds it.
pub(super) fn append_event(
    change: &Path,
    reaped: &ReapedLock,
    now_ms: i64,
) -> Result<(), PassError> {
    let text = ChangeState::at(change).try_events(EventStream::Task(&reaped.task))?;
    if recorded(text.as_deref(), reaped.pid, reaped.started_at) {
        return Ok(());
    }
    let envelope = Envelope {
        timestamp: time::format_utc(now_ms),
        event: Event::LockReaped(LockReapedData {
            task: reaped.task.clone(),
            reason: reaped.reason,
            pid: reaped.pid,
            started_at: reaped.started_at,
        }),
    };
    append(change, EventStream::Task(&reaped.task), &envelope)
}

/// Appends one `stray_stopped` line to a task's event file.
pub(super) fn append_stray(
    change: &Path,
    task: &str,
    process: u32,
    group: u32,
    now_ms: i64,
) -> Result<(), PassError> {
    let envelope = Envelope {
        timestamp: time::format_utc(now_ms),
        event: Event::StrayStopped(StrayStoppedData {
            task: task.to_owned(),
            pid: process,
            pgid: group,
        }),
    };
    append(change, EventStream::Task(task), &envelope)
}

/// Whether an event file's text already holds a `lock_reaped` line for a lock.
fn recorded(text: Option<&str>, pid: u32, started_at: i64) -> bool {
    text.is_some_and(|text| {
        text.lines().any(|line| {
            matches!(
                parse_event_line(line),
                Ok(Envelope {
                    event: Event::LockReaped(data),
                    ..
                }) if data.pid == pid && data.started_at == started_at
            )
        })
    })
}
