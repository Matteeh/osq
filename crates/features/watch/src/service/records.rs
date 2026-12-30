//! Writing, reading back and removing the watch service's two records.
//!
//! Each record is one line of compact JSON and `\n`, written through
//! rust-storage `write_durable` after the folder exists, so a reader sees the
//! old record or the new one.

use std::fs;
use std::io;
use std::path::Path;

use osq_kernel_storage::WatcherMode;
use osq_kernel_storage::write_durable;
use serde_json::{Value, json};

use super::time::format_utc;

/// The version a watcher record names: the crate's own package version.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The commit a watcher record names, since the Rust binary carries none.
const COMMIT: &str = "rust";

/// Writes `<dir>/service.json` for a supervisor.
///
/// The object holds exactly `pid`, `startedAt` and `log`, with the log's path
/// as text.
///
/// # Errors
///
/// Returns the error of the folder creation or of the durable write.
///
/// Implements: rust-watch/watch-records
pub fn write_service_record(dir: &Path, pid: u32, started_ms: i64, log: &Path) -> io::Result<()> {
    let record = json!({
        "pid": pid,
        "startedAt": format_utc(started_ms),
        "log": log.to_string_lossy(),
    });
    write_record(dir, "service", &record)
}

/// Writes `<dir>/server.json` for a server supervisor.
///
/// The object holds exactly `pid`, `startedAt`, `log` and `url`.
///
/// # Errors
///
/// Returns the error of the folder creation or of the durable write.
///
/// Implements: rust-watch/server-records
pub fn write_server_record(
    dir: &Path,
    pid: u32,
    started_ms: i64,
    log: &Path,
    url: &str,
) -> io::Result<()> {
    let record = json!({
        "pid": pid,
        "startedAt": format_utc(started_ms),
        "log": log.to_string_lossy(),
        "url": url,
    });
    write_record(dir, "server", &record)
}

/// Writes `<dir>/watcher.json` for a loop.
///
/// The object holds exactly `pid`, `mode`, `version`, `commit`, `startedAt`
/// and `waiting`, which is `null`.
///
/// # Errors
///
/// Returns the error of the folder creation or of the durable write.
///
/// Implements: rust-watch/watch-records
pub fn write_watcher_record(
    dir: &Path,
    pid: u32,
    mode: WatcherMode,
    started_ms: i64,
) -> io::Result<()> {
    let mode = match mode {
        WatcherMode::Background => "background",
        WatcherMode::Terminal => "terminal",
    };
    let record = json!({
        "pid": pid,
        "mode": mode,
        "version": VERSION,
        "commit": COMMIT,
        "startedAt": format_utc(started_ms),
        "waiting": Value::Null,
    });
    write_record(dir, "watcher", &record)
}

/// Whether `<dir>/<name>.json` reads as an object whose `pid` is `pid`.
///
/// Implements: rust-watch/watch-records
#[must_use]
pub fn record_names_pid(dir: &Path, name: &str, pid: u32) -> bool {
    read_pid(&record_path(dir, name)) == Some(u64::from(pid))
}

/// Removes `<dir>/<name>.json`, and only when it names `pid`.
///
/// A record that names another pid, or does not read, leaves every file in
/// place and gives `false`.
///
/// # Errors
///
/// Returns the error of removing the record the test named.
///
/// Implements: rust-watch/watch-records
pub fn remove_watch_record(dir: &Path, name: &str, pid: u32) -> io::Result<bool> {
    if !record_names_pid(dir, name, pid) {
        return Ok(false);
    }
    fs::remove_file(record_path(dir, name))?;
    Ok(true)
}

/// Writes one record object as one line of compact JSON and `\n`.
fn write_record(dir: &Path, name: &str, record: &Value) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut bytes = serde_json::to_vec(record).map_err(io::Error::other)?;
    bytes.push(b'\n');
    write_durable(&record_path(dir, name), &bytes)
}

/// The path of the record named `name` in `dir`.
fn record_path(dir: &Path, name: &str) -> std::path::PathBuf {
    dir.join(format!("{name}.json"))
}

/// Reads a record's `pid` as a number, or none when it does not read.
fn read_pid(path: &Path) -> Option<u64> {
    let content = fs::read_to_string(path).ok()?;
    let value: Value = serde_json::from_str(&content).ok()?;
    value.as_object()?.get("pid")?.as_u64()
}
