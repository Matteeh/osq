//! Stopping recorded process groups whose task keeps no running lock.
//!
//! Implements: rust-loop/stray-groups

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_harnesses::{process_record_alive, read_process_record, stop_process_group};

use super::lock;
use super::{ReapCheck, StoppedGroup};
use crate::pass_input::PassError;

/// The suffix of one recorded process file.
const RECORD_SUFFIX: &str = ".process.json";

/// Stops and removes the recorded groups whose task keeps no lock.
pub(super) fn reap_strays(
    change: &Path,
    folder: &str,
    check: &ReapCheck<'_>,
    kept: &BTreeSet<String>,
) -> Result<Vec<StoppedGroup>, PassError> {
    let mut stopped = Vec::new();
    for path in lock::running_paths(change)? {
        let Some(task) = record_task(&path) else {
            continue;
        };
        let Some(record) = read_process_record(&path) else {
            continue;
        };
        if !process_record_alive(check.proc_root, &record) {
            remove_record(&path)?;
            continue;
        }
        if kept.contains(&task) {
            continue;
        }
        let _ = stop_process_group(check.proc_root, &record, check.grace);
        lock::append_stray(change, &task, record.pid, record.pgid, check.now_ms)?;
        remove_record(&path)?;
        stopped.push(StoppedGroup {
            folder: folder.to_owned(),
            task,
            pid: record.pid,
            pgid: record.pgid,
        });
    }
    Ok(stopped)
}

/// Gives the task a process record file names, or none for another file.
fn record_task(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    Some(name.strip_suffix(RECORD_SUFFIX)?.to_owned())
}

/// Removes a process record file.
fn remove_record(path: &Path) -> Result<(), PassError> {
    fs::remove_file(path).map_err(|error| io_error(path, &error))
}

/// Builds an I/O error for a file.
fn io_error(file: &Path, error: &std::io::Error) -> PassError {
    PassError::Io {
        file: PathBuf::from(file),
        message: error.to_string(),
    }
}
