//! The task's running lock, taken only when no other run holds it.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use osq_core::FeatureError;

use super::time;

/// The folder the kernel reads its process table from.
const PROC_ROOT: &str = "/proc";

/// What acquiring a task's lock ended with.
pub(crate) enum Acquired {
    /// This run created the lock.
    Fresh,
    /// An earlier run's lock was taken over, with its start time.
    Adopted(i64),
    /// Another live run holds the lock.
    Busy,
}

/// The `.run/running/<task>.pid` path of one task.
///
/// Implements: rust-run/run-lock
fn lock_path(folder: &Path, task: &str) -> PathBuf {
    folder
        .join(".run")
        .join("running")
        .join(format!("{task}.pid"))
}

/// The output file that makes a lock adoptable while its task has not ended.
///
/// Implements: rust-run/run-lock
fn output_path(folder: &Path, task: &str) -> PathBuf {
    folder
        .join(".run")
        .join("output")
        .join(format!("{task}.jsonl"))
}

/// Whether the task's lock can be taken over and finished from its files.
///
/// Implements: rust-run/run-lock
pub(crate) fn adoptable(folder: &Path, task: &str) -> bool {
    adoptable_started(folder, task).is_some()
}

/// The taken-over lock's start time when the task is adoptable.
///
/// Implements: rust-run/run-lock
fn adoptable_started(folder: &Path, task: &str) -> Option<i64> {
    let text = fs::read_to_string(lock_path(folder, task)).ok()?;
    let (pid, started_at) = parse_lock(&text)?;
    let ours = pid == std::process::id();
    let absent = !Path::new(PROC_ROOT).join(pid.to_string()).exists();
    if !(ours || absent) {
        return None;
    }
    output_path(folder, task).exists().then_some(started_at)
}

/// Creates the lock, or takes an adoptable lock over.
///
/// # Errors
///
/// Returns a `Failed` error with the command `run` when the running folder or
/// a lock file cannot be created, written or renamed.
///
/// Implements: rust-run/run-lock
pub(crate) fn acquire(folder: &Path, task: &str) -> Result<Acquired, FeatureError> {
    let path = lock_path(folder, task);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| failed(parent, &error))?;
    }
    let payload = format!(
        "{{\"pid\":{},\"startedAt\":{}}}",
        std::process::id(),
        time::now_ms()
    );
    let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            return take_over(folder, task, &path, &payload);
        }
        Err(error) => return Err(failed(&path, &error)),
    };
    file.write_all(payload.as_bytes())
        .map_err(|error| failed(&path, &error))?;
    Ok(Acquired::Fresh)
}

/// Takes an adoptable lock over, so only one of two runs can finish its task.
///
/// Implements: rust-run/run-lock
fn take_over(
    folder: &Path,
    task: &str,
    path: &Path,
    payload: &str,
) -> Result<Acquired, FeatureError> {
    let Some(started_at) = adoptable_started(folder, task) else {
        return Ok(Acquired::Busy);
    };
    let adopting = adopting_path(path);
    if fs::rename(path, &adopting).is_err() {
        return Ok(Acquired::Busy);
    }
    let mut file = match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(file) => file,
        Err(error) => {
            let _ = fs::remove_file(&adopting);
            return Err(failed(path, &error));
        }
    };
    if let Err(error) = file.write_all(payload.as_bytes()) {
        let _ = fs::remove_file(&adopting);
        return Err(failed(path, &error));
    }
    let _ = fs::remove_file(&adopting);
    Ok(Acquired::Adopted(started_at))
}

/// The temporary name an old lock is renamed to while it is taken over.
///
/// Implements: rust-run/run-lock
fn adopting_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".adopting");
    PathBuf::from(name)
}

/// Reads the object rust-run writes into a lock, or none for other text.
///
/// Implements: rust-run/run-lock
fn parse_lock(text: &str) -> Option<(u32, i64)> {
    let inner = text.trim().strip_prefix('{')?.strip_suffix('}')?;
    let mut pid = None;
    let mut started_at = None;
    for field in inner.split(',') {
        let (key, value) = field.split_once(':')?;
        match key.trim() {
            "\"pid\"" => pid = Some(value.trim().parse::<u32>().ok()?),
            "\"startedAt\"" => started_at = Some(value.trim().parse::<i64>().ok()?),
            _ => {}
        }
    }
    Some((pid?, started_at?))
}

/// Removes the lock, tolerating a lock that is already absent.
///
/// Implements: rust-run/run-lock
pub(crate) fn release(folder: &Path, task: &str) {
    let _ = fs::remove_file(lock_path(folder, task));
}

/// Builds the failed error for a lock path that could not be written.
///
/// Implements: rust-run/run-lock
fn failed(path: &Path, error: &std::io::Error) -> FeatureError {
    FeatureError::failed("run", format!("cannot write {}: {error}", path.display()))
}
