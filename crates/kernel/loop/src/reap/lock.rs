//! Reading a change's running locks, deciding which to reap, and appending
//! one event per reaped lock.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use osq_core::event::{DeadReason, Envelope, Event, LockReapedData, StrayStoppedData, event_line};
use osq_core::parse_event_line;
use osq_kernel_storage::append_line;
use serde_json::Value;

use super::time;
use super::{ReapCheck, ReapedLock};
use crate::pass_input::PassError;

/// The lock's `.pid` suffix.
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

/// Reads every entry path in a change's `.run/running` folder, in name order.
pub(super) fn running_paths(change: &Path) -> Result<Vec<PathBuf>, PassError> {
    let running = change.join(".run").join("running");
    let entries = match fs::read_dir(&running) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(io_error(&running, &error)),
    };
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| io_error(&running, &error))?;
        paths.push(entry.path());
    }
    paths.sort();
    Ok(paths)
}

/// Reads every `.pid` lock of a change, in name order.
pub(super) fn read_locks(change: &Path) -> Result<Vec<LockFile>, PassError> {
    let mut locks = Vec::new();
    for path in running_paths(change)? {
        if path
            .extension()
            .is_none_or(|extension| extension != LOCK_SUFFIX)
        {
            continue;
        }
        let Some(task) = path.file_stem() else {
            continue;
        };
        let task = task.to_string_lossy().into_owned();
        if let Some(lock) = read_lock(&path, task)? {
            locks.push(lock);
        }
    }
    Ok(locks)
}

/// Reads one lock, or gives none when it vanished after the listing.
fn read_lock(path: &Path, task: String) -> Result<Option<LockFile>, PassError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_error(path, &error)),
    };
    if let Some((pid, started_at)) = parse_lock(&text) {
        return Ok(Some(LockFile {
            task,
            pid,
            started_at,
            readable: true,
        }));
    }
    let started_at = modified_ms(path)?;
    Ok(Some(LockFile {
        task,
        pid: 0,
        started_at,
        readable: false,
    }))
}

/// Reads the object rust-run writes into a lock, or none for other text.
fn parse_lock(text: &str) -> Option<(u32, i64)> {
    let value: Value = serde_json::from_str(text).ok()?;
    let object = value.as_object()?;
    let pid = u32::try_from(object.get("pid")?.as_u64()?).ok()?;
    let started_at = object.get("startedAt")?.as_i64()?;
    Some((pid, started_at))
}

/// Reads a file's modified time in epoch milliseconds.
fn modified_ms(path: &Path) -> Result<i64, PassError> {
    let modified = fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .map_err(|error| io_error(path, &error))?;
    let millis = modified
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis());
    Ok(i64::try_from(millis).unwrap_or(i64::MAX))
}

/// Whether a change holds the output file that makes a task's crashed lock
/// adoptable.
pub(super) fn has_output(change: &Path, task: &str) -> bool {
    change
        .join(".run")
        .join("output")
        .join(format!("{task}.jsonl"))
        .exists()
}

/// Gives the duration in whole milliseconds, saturating at `i64::MAX`.
pub(super) fn stale_ms(stale: Duration) -> i64 {
    i64::try_from(stale.as_millis()).unwrap_or(i64::MAX)
}

/// Why a lock is reaped, or none when its holder is live and it is fresh.
pub(super) fn reason(lock: &LockFile, check: &ReapCheck<'_>) -> Option<DeadReason> {
    let age = i128::from(check.now_ms) - i128::from(lock.started_at);
    if age > i128::from(stale_ms(check.stale)) {
        return Some(DeadReason::Timeout);
    }
    if !lock.readable {
        return None;
    }
    let own = lock.pid == check.own_pid;
    if (own && !check.lane_live) || (!own && !check.proc_root.join(lock.pid.to_string()).exists()) {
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
    let file = task_events(change, &reaped.task);
    if recorded(&file, reaped.pid, reaped.started_at)? {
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
    write_envelope(&file, &envelope)
}

/// Appends one `stray_stopped` line to a task's event file.
pub(super) fn append_stray(
    change: &Path,
    task: &str,
    process: u32,
    group: u32,
    now_ms: i64,
) -> Result<(), PassError> {
    let file = task_events(change, task);
    let envelope = Envelope {
        timestamp: time::format_utc(now_ms),
        event: Event::StrayStopped(StrayStoppedData {
            task: task.to_owned(),
            pid: process,
            pgid: group,
        }),
    };
    write_envelope(&file, &envelope)
}

/// Gives a task's event file below a change.
fn task_events(change: &Path, task: &str) -> PathBuf {
    change
        .join(".run")
        .join("events")
        .join(format!("{task}.jsonl"))
}

/// Writes one event line to a file, creating its folder.
fn write_envelope(file: &Path, envelope: &Envelope) -> Result<(), PassError> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|error| io_error(file, &error))?;
    }
    append_line(file, &event_line(envelope)).map_err(|error| io_error(file, &error))
}

/// Whether an event file already holds a `lock_reaped` line for a lock.
fn recorded(file: &Path, pid: u32, started_at: i64) -> Result<bool, PassError> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(io_error(file, &error)),
    };
    Ok(text.lines().any(|line| {
        matches!(
            parse_event_line(line),
            Ok(Envelope {
                event: Event::LockReaped(data),
                ..
            }) if data.pid == pid && data.started_at == started_at
        )
    }))
}

/// Builds an I/O error for a file.
fn io_error(file: &Path, error: &std::io::Error) -> PassError {
    PassError::Io {
        file: PathBuf::from(file),
        message: error.to_string(),
    }
}
