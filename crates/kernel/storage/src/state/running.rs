//! Holding a task for one run through its running record.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use super::records::folder_names;
use super::{ChangeState, StateRecord};

/// The folder the kernel reads its process table from.
const PROC_ROOT: &str = "/proc";

/// The run that holds a task.
///
/// Implements: rust-storage/task-holds
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskHolder {
    /// The holding process's id.
    pub pid: u32,
    /// When the run started, in epoch milliseconds.
    pub started_at: i64,
}

/// What acquiring a task's hold ended with.
///
/// Implements: rust-storage/task-holds
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskHold {
    /// This process created the record.
    Fresh,
    /// An earlier run's record was taken over, with its start time.
    Adopted(i64),
    /// Another live run holds the record.
    Busy,
}

impl ChangeState {
    /// Holds `task` for this process, or adopts an adoptable record.
    ///
    /// # Errors
    ///
    /// Returns the error of creating the running folder or the record.
    ///
    /// Implements: rust-storage/task-holds
    pub fn hold_task(&self, task: &str, now_ms: i64) -> io::Result<TaskHold> {
        let path = self.running_path(task);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let payload = format!(
            "{{\"pid\":{},\"startedAt\":{}}}",
            std::process::id(),
            now_ms
        );
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                return self.take_over(task, &path, &payload);
            }
            Err(error) => return Err(error),
        };
        file.write_all(payload.as_bytes())?;
        Ok(TaskHold::Fresh)
    }

    /// Gives whether `task`'s record can be adopted by this process.
    ///
    /// Implements: rust-storage/task-holds
    #[must_use]
    pub fn can_adopt_task(&self, task: &str) -> bool {
        self.adoptable_started(task).is_some()
    }

    /// Gives the run `task`'s record names, and none when it does not read.
    ///
    /// Implements: rust-storage/task-holds
    #[must_use]
    pub fn task_holder(&self, task: &str) -> Option<TaskHolder> {
        let text = self.read(StateRecord::Running(task))?;
        let (pid, started_at) = parse_lock(&text)?;
        Some(TaskHolder { pid, started_at })
    }

    /// Gives the names of tasks that have a running record, in byte order.
    ///
    /// Implements: rust-storage/task-holds
    #[must_use]
    pub fn running_tasks(&self) -> Vec<String> {
        folder_names(&self.folder().join(".run").join("running"))
            .into_iter()
            .filter_map(|name| name.strip_suffix(".pid").map(str::to_owned))
            .collect()
    }

    /// Gives the `pid` number a running record holds, whatever else it holds.
    ///
    /// Implements: rust-storage/task-holds
    #[must_use]
    pub fn task_pid(&self, task: &str) -> Option<i64> {
        parse_pid(&self.read(StateRecord::Running(task))?)
    }

    /// Removes `task`'s record, tolerating a missing record.
    ///
    /// Implements: rust-storage/task-holds
    pub fn release_task(&self, task: &str) {
        let _ = fs::remove_file(self.running_path(task));
    }

    /// The `.run/running/<task>.pid` path of `task`.
    ///
    /// Implements: rust-storage/task-holds
    fn running_path(&self, task: &str) -> PathBuf {
        self.folder().join(StateRecord::Running(task).path())
    }

    /// The taken-over record's start time when `task` is adoptable.
    ///
    /// Implements: rust-storage/task-holds
    fn adoptable_started(&self, task: &str) -> Option<i64> {
        let text = self.read(StateRecord::Running(task))?;
        let (pid, started_at) = parse_lock(&text)?;
        let ours = pid == std::process::id();
        let absent = !Path::new(PROC_ROOT).join(pid.to_string()).exists();
        if !(ours || absent) {
            return None;
        }
        self.output_folder()
            .join(format!("{task}.jsonl"))
            .exists()
            .then_some(started_at)
    }

    /// Takes an adoptable record over, so only one run can finish its task.
    ///
    /// Implements: rust-storage/task-holds
    fn take_over(&self, task: &str, path: &Path, payload: &str) -> io::Result<TaskHold> {
        let Some(started_at) = self.adoptable_started(task) else {
            return Ok(TaskHold::Busy);
        };
        let adopting = adopting_path(path);
        if fs::rename(path, &adopting).is_err() {
            return Ok(TaskHold::Busy);
        }
        let mut file = match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(file) => file,
            Err(error) => {
                let _ = fs::remove_file(&adopting);
                return Err(error);
            }
        };
        if let Err(error) = file.write_all(payload.as_bytes()) {
            let _ = fs::remove_file(&adopting);
            return Err(error);
        }
        let _ = fs::remove_file(&adopting);
        Ok(TaskHold::Adopted(started_at))
    }
}

/// The temporary name an old record is renamed to while it is taken over.
///
/// Implements: rust-storage/task-holds
fn adopting_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".adopting");
    PathBuf::from(name)
}

/// Reads the `pid` number from a JSON object, whatever else it holds.
///
/// Implements: rust-storage/task-holds
fn parse_pid(text: &str) -> Option<i64> {
    let inner = text.trim().strip_prefix('{')?.strip_suffix('}')?;
    for field in inner.split(',') {
        let Some((key, value)) = field.split_once(':') else {
            continue;
        };
        if key.trim() == "\"pid\"" {
            return value.trim().parse::<i64>().ok();
        }
    }
    None
}

/// Reads the object rust-run writes into a record, or none for other text.
///
/// Implements: rust-storage/task-holds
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
