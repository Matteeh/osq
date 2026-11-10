//! Recording a running program's pid, group and start time, and reading it back.

use std::fs;
use std::path::Path;

use osq_kernel_storage::write_durable;
use serde_json::Value;

use crate::strays::stat_start_ticks;

/// The folder the kernel keeps its process table in.
const PROC_ROOT: &str = "/proc";

/// The stat file inside one process folder.
const STAT: &str = "stat";

/// What one program run recorded about its process.
///
/// Implements: rust-harnesses/process-records
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessRecord {
    /// The program's process id.
    pub pid: u32,
    /// The program's process group id.
    pub pgid: u32,
    /// The process start time in clock ticks since boot, when it was read.
    pub start_ticks: Option<u64>,
}

/// Writes a process record, creating its folder, and fails nothing.
pub(crate) fn write_record(path: &Path, record: &ProcessRecord) {
    let Some(folder) = path.parent() else {
        return;
    };
    if fs::create_dir_all(folder).is_err() {
        return;
    }
    let ticks = record
        .start_ticks
        .map_or_else(|| "null".to_owned(), |ticks| ticks.to_string());
    let text = format!(
        "{{\"pid\":{},\"pgid\":{},\"startTicks\":{ticks}}}\n",
        record.pid, record.pgid
    );
    let _ = write_durable(path, text.as_bytes());
}

/// Reads a process's start ticks from the live kernel table, when it can.
pub(crate) fn live_start_ticks(pid: u32) -> Option<u64> {
    let stat = fs::read_to_string(Path::new(PROC_ROOT).join(pid.to_string()).join(STAT)).ok()?;
    stat_start_ticks(&stat)
}

/// Removes a process record after its run ended, and fails nothing.
pub(crate) fn remove_record(path: &Path) {
    let _ = fs::remove_file(path);
}

/// Reads a process record, giving none when the file is missing or malformed.
///
/// Implements: rust-harnesses/process-records
#[must_use]
pub fn read_process_record(path: &Path) -> Option<ProcessRecord> {
    let text = fs::read_to_string(path).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    let object = value.as_object()?;
    let process = u32::try_from(object.get("pid")?.as_u64()?).ok()?;
    let group = u32::try_from(object.get("pgid")?.as_u64()?).ok()?;
    let start_ticks = match object.get("startTicks")? {
        Value::Null => None,
        Value::Number(number) => Some(number.as_u64()?),
        _ => return None,
    };
    Some(ProcessRecord {
        pid: process,
        pgid: group,
        start_ticks,
    })
}

/// Reads a process's state, field 3, from its stat text.
pub(crate) fn stat_state(stat: &str) -> Option<char> {
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .next()?
        .chars()
        .next()
}

/// Whether a process is a zombie that only its parent can reap.
fn is_zombie(proc_root: &Path, pid: u32) -> bool {
    let Ok(stat) = fs::read_to_string(proc_root.join(pid.to_string()).join(STAT)) else {
        return false;
    };
    stat_state(&stat) == Some('Z')
}

/// Whether the process a record names has ended, counting a zombie as ended.
pub(crate) fn process_ended(proc_root: &Path, record: &ProcessRecord) -> bool {
    !process_record_alive(proc_root, record) || is_zombie(proc_root, record.pid)
}

/// Whether the process a record names is still the one the record saw.
///
/// Implements: rust-harnesses/process-record-liveness
#[must_use]
pub fn process_record_alive(proc_root: &Path, record: &ProcessRecord) -> bool {
    let Ok(stat) = fs::read_to_string(proc_root.join(record.pid.to_string()).join(STAT)) else {
        return false;
    };
    match record.start_ticks {
        None => true,
        Some(ticks) => stat_start_ticks(&stat) == Some(ticks),
    }
}
