//! The background start mode: starting the supervisor detached from the
//! terminal.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use osq_core::{FeatureError, Output};

use crate::feature::{Setup, failed, refuse_live_record};

/// Linux's `O_APPEND`, so every write to the service's log goes at its end.
const LOG_APPEND: i32 = 0o2000;

/// Runs the start mode: starts the supervisor in its own process group.
///
/// The service's log is created and opened for appending first, and the
/// supervisor's stdin is empty while its output goes to that log. The start
/// does not wait for the supervisor and writes no record.
///
/// # Errors
///
/// Returns `Failed` for a live record, for a state folder or log that cannot
/// be opened, and for a program that cannot be started.
///
/// Implements: rust-watch/background-start
pub(crate) fn run(setup: &Setup) -> Result<Output, FeatureError> {
    refuse_live_record(setup)?;
    let log = open_log(&setup.log).map_err(|error| failed(error.to_string()))?;
    let errors = log.try_clone().map_err(|error| failed(error.to_string()))?;
    let child = Command::new(&setup.program)
        .args(["watch", "--supervisor"])
        .current_dir(&setup.root)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(errors))
        .process_group(0)
        .spawn()
        .map_err(|error| failed(format!("cannot start the watch service: {error}")))?;
    let pid = child.id();
    Ok(Output::text(format!(
        "osq watch is running in the background (pid {pid}). Log: {}\n",
        setup.log.display()
    )))
}

/// Creates the log's folder and opens the log so writes append to it.
fn open_log(log: &Path) -> io::Result<File> {
    if let Some(folder) = log.parent() {
        fs::create_dir_all(folder)?;
    }
    OpenOptions::new()
        .create(true)
        .write(true)
        .custom_flags(LOG_APPEND)
        .open(log)
}
