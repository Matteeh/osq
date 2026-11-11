//! Appending fixed-form, timestamped lines to the service's capped log.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use osq_kernel_storage::append_line;

use super::time::format_utc;

/// Appends one line to the service's log, rotating a log over its cap.
///
/// The line is `<utc of now_ms> <message>\n`, and the log's folder and file
/// are created when missing. Before the line is appended, a log larger than
/// `max_bytes` is renamed to its one older copy, the same path with `.1`
/// added.
///
/// # Errors
///
/// Returns the error of creating the folder, rotating the log, or appending
/// the line.
///
/// Implements: rust-watch/watch-log
pub fn append_watch_log(log: &Path, max_bytes: u64, now_ms: i64, message: &str) -> io::Result<()> {
    if let Some(folder) = log.parent() {
        fs::create_dir_all(folder)?;
    }
    rotate(log, max_bytes)?;
    let line = format!("{} {message}", format_utc(now_ms));
    append_line(log, &line)
}

/// Renames the log to its older copy when it is larger than `max_bytes`.
fn rotate(log: &Path, max_bytes: u64) -> io::Result<()> {
    let Ok(metadata) = fs::metadata(log) else {
        return Ok(());
    };
    if metadata.len() > max_bytes {
        fs::rename(log, rotated(log))?;
    }
    Ok(())
}

/// The log's one older copy: its path with `.1` added.
fn rotated(log: &Path) -> PathBuf {
    let mut rotated = OsString::from(log.as_os_str());
    rotated.push(".1");
    PathBuf::from(rotated)
}
