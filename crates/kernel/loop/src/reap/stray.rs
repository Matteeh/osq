//! Stopping recorded process groups whose task keeps no running lock.
//!
//! Implements: rust-loop/stray-groups

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use osq_kernel_harnesses::{process_record_alive, read_process_record, stop_process_group};
use osq_kernel_storage::ChangeState;

use super::lock;
use super::{ReapCheck, StoppedGroup};
use crate::pass_input::PassError;

/// The suffix of a verify's process record after the process suffix is gone.
const VERIFY_SUFFIX: &str = ".verify";

/// The suffix of a format command's process record after the process suffix
/// is gone.
const FORMAT_SUFFIX: &str = ".format";

/// What a process record file belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RecordKind {
    /// The record of a task's harness.
    Harness,
    /// The record of a command the change's run is running.
    Command,
}

/// Stops and removes the recorded groups whose task keeps no lock.
pub(super) fn reap_strays(
    change: &Path,
    folder: &str,
    check: &ReapCheck<'_>,
    kept: &BTreeSet<String>,
    adoptable: &[String],
) -> Result<Vec<StoppedGroup>, PassError> {
    let mut stopped = Vec::new();
    let holds_run = kept
        .iter()
        .any(|task| !adoptable.iter().any(|adopted| adopted == task));
    for (name, path) in ChangeState::at(change).process_records()? {
        let (task, kind) = record_task(&name);
        let Some(record) = read_process_record(&path) else {
            continue;
        };
        if !process_record_alive(check.proc_root, &record) {
            remove_record(&path);
            continue;
        }
        let keeps = match kind {
            RecordKind::Harness => kept.contains(&task),
            RecordKind::Command => holds_run,
        };
        if keeps {
            continue;
        }
        let _ = stop_process_group(check.proc_root, &record, check.grace);
        lock::append_stray(change, &task, record.pid, record.pgid, check.now_ms)?;
        remove_record(&path);
        stopped.push(StoppedGroup {
            folder: folder.to_owned(),
            task,
            pid: record.pid,
            pgid: record.pgid,
        });
    }
    Ok(stopped)
}

/// Gives the task a process record name names and what it belongs to.
fn record_task(name: &str) -> (String, RecordKind) {
    if let Some(task) = name.strip_suffix(VERIFY_SUFFIX) {
        return (task.to_owned(), RecordKind::Command);
    }
    if let Some(task) = name.strip_suffix(FORMAT_SUFFIX) {
        return (task.to_owned(), RecordKind::Command);
    }
    (name.to_owned(), RecordKind::Harness)
}

/// Removes a process record file, ignoring why it could not be removed.
fn remove_record(path: &Path) {
    let _ = fs::remove_file(path);
}
