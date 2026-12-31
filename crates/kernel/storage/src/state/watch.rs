//! Answering what runs in a change and which state a watcher watches.

use std::ffi::OsStr;
use std::fmt;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::{ChangeState, EventStream, TaskHolder};
use crate::files;

/// A state file that could not be read, with the operating system's message.
///
/// Implements: rust-storage/task-locks
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateFileError {
    /// The file that could not be read.
    pub file: PathBuf,
    /// The operating system's message.
    pub message: String,
}

impl StateFileError {
    /// Builds the error for `file` from `error`.
    ///
    /// Implements: rust-storage/task-locks
    fn io(file: &Path, error: &io::Error) -> Self {
        Self {
            file: file.to_path_buf(),
            message: error.to_string(),
        }
    }
}

/// Builds the error for `file` from `error`, for a file that cannot be read.
///
/// Implements: rust-storage/stored-files
pub(super) fn unread(file: &Path, error: &io::Error) -> StateFileError {
    StateFileError::io(file, error)
}

impl fmt::Display for StateFileError {
    /// Writes the file and the operating system's message as `<file>: <message>`.
    ///
    /// Implements: rust-storage/task-locks
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.file.display(), self.message)
    }
}

impl std::error::Error for StateFileError {}

/// One `Running` record of a change and the run it names, when it reads.
///
/// Implements: rust-storage/task-locks
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskLock {
    /// The task the record names.
    pub task: String,
    /// The run the record names, and none when the text does not read.
    pub holder: Option<TaskHolder>,
    /// The run's start time, or when the record was written in epoch milliseconds.
    pub started_at: i64,
}

/// One open event file a reader goes on in.
///
/// Implements: rust-storage/event-files
#[derive(Debug)]
pub struct EventFile {
    /// The file's path.
    path: PathBuf,
    /// The size the file had when it was opened.
    size: u64,
}

impl EventFile {
    /// Opens `path` and remembers the size it had.
    ///
    /// Implements: rust-storage/event-files
    fn open(path: &Path) -> io::Result<Self> {
        let size = files::size(path)?;
        Ok(Self {
            path: path.to_path_buf(),
            size,
        })
    }

    /// Gives the size the file had when it was opened.
    ///
    /// Implements: rust-storage/event-files
    #[must_use]
    pub fn size(&self) -> u64 {
        self.size
    }

    /// Gives whether `offset` is 0 or follows a newline.
    ///
    /// # Errors
    ///
    /// Returns an error when `offset` is past the end of the file or the file
    /// cannot be read.
    ///
    /// Implements: rust-storage/event-files
    pub fn starts_line(&mut self, offset: u64) -> io::Result<bool> {
        if offset == 0 {
            return Ok(true);
        }
        if offset > self.size {
            return Err(offset_past_end());
        }
        let bytes = files::read_from(&self.path, offset - 1)?;
        Ok(bytes.first() == Some(&b'\n'))
    }

    /// Gives every byte from `offset` on.
    ///
    /// # Errors
    ///
    /// Returns an error when `offset` is past the end of the file or the file
    /// cannot be read.
    ///
    /// Implements: rust-storage/event-files
    pub fn read_from(&mut self, offset: u64) -> io::Result<Vec<u8>> {
        if offset > self.size {
            return Err(offset_past_end());
        }
        files::read_from(&self.path, offset)
    }
}

impl ChangeState {
    /// Gives one lock for each `Running` record, in byte order of the file names.
    ///
    /// # Errors
    ///
    /// Returns an error naming the file when `.run/running` or a record cannot
    /// be read.
    ///
    /// Implements: rust-storage/task-locks
    pub fn task_locks(&self) -> Result<Vec<TaskLock>, StateFileError> {
        let folder = self.folder().join(".run").join("running");
        let mut locks = Vec::new();
        for name in folder_files(&folder)? {
            let Some(task) = name.strip_suffix(".pid") else {
                continue;
            };
            let path = folder.join(&name);
            let Some(text) = read_text(&path)? else {
                continue;
            };
            let (holder, started_at) = match super::running::parse_holder(&text) {
                Some(holder) => (Some(holder), holder.started_at),
                None => match writing_ms(&path) {
                    Some(started_at) => (None, started_at),
                    None => continue,
                },
            };
            locks.push(TaskLock {
                task: task.to_owned(),
                holder,
                started_at,
            });
        }
        Ok(locks)
    }

    /// Gives the name and path of each process record, in byte order.
    ///
    /// # Errors
    ///
    /// Returns an error naming the file when `.run/running` or an entry cannot
    /// be read.
    ///
    /// Implements: rust-storage/task-locks
    pub fn process_records(&self) -> Result<Vec<(String, PathBuf)>, StateFileError> {
        let folder = self.folder().join(".run").join("running");
        let mut records = Vec::new();
        for name in folder_files(&folder)? {
            let Some(task) = name.strip_suffix(".process.json") else {
                continue;
            };
            records.push((task.to_owned(), folder.join(&name)));
        }
        Ok(records)
    }

    /// Gives `stream`'s text, and none when it is missing.
    ///
    /// # Errors
    ///
    /// Returns an error naming the file when it cannot be read.
    ///
    /// Implements: rust-storage/task-locks
    pub fn try_events(&self, stream: EventStream<'_>) -> Result<Option<String>, StateFileError> {
        let path = self.folder().join(".run/events").join(stream.file_name());
        read_text(&path)
    }

    /// Gives the names of `.jsonl` files under `.run/events/` in byte order.
    ///
    /// A folder is not one.
    ///
    /// Implements: rust-storage/event-files
    #[must_use]
    pub fn event_file_names(&self) -> Vec<String> {
        let folder = self.folder().join(".run/events");
        folder_files(&folder)
            .unwrap_or_default()
            .into_iter()
            .filter(|name| name.strip_suffix(".jsonl").is_some())
            .collect()
    }

    /// Opens the event file named `name`.
    ///
    /// # Errors
    ///
    /// Returns the error of opening the file.
    ///
    /// Implements: rust-storage/event-files
    pub fn open_event_file(&self, name: &str) -> io::Result<EventFile> {
        let path = self.folder().join(".run/events").join(name);
        EventFile::open(&path)
    }

    /// Gives `.run` in this change's folder.
    ///
    /// Implements: rust-storage/watched-state
    #[must_use]
    pub fn watched_folder(&self) -> PathBuf {
        self.folder().join(".run")
    }
}

/// Gives whether `path` changes nothing about a change's state.
///
/// It is named `delivery.lock`, or it lies in or under `.run/delivered/` or
/// `.run/output/`.
///
/// Implements: rust-storage/watched-state
#[must_use]
pub fn is_state_bookkeeping(path: &Path) -> bool {
    if path.file_name() == Some(OsStr::new("delivery.lock")) {
        return true;
    }
    let mut components = path.components().peekable();
    while let Some(component) = components.next() {
        if component.as_os_str() != OsStr::new(".run") {
            continue;
        }
        let Some(next) = components.peek() else {
            continue;
        };
        let name = next.as_os_str();
        if name == OsStr::new("delivered") || name == OsStr::new("output") {
            return true;
        }
    }
    false
}

/// The names of the files in `folder` in byte order, or none when it is missing.
///
/// Implements: rust-storage/task-locks
/// Implements: rust-storage/event-files
fn folder_files(folder: &Path) -> Result<Vec<String>, StateFileError> {
    let names = match files::names(folder) {
        Ok(names) => names,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(StateFileError::io(folder, &error)),
    };
    Ok(names
        .into_iter()
        .filter(|name| files::is_file(&folder.join(name)))
        .collect())
}

/// Reads `path`'s text, giving none when it is missing.
///
/// Implements: rust-storage/task-locks
/// Implements: rust-storage/event-files
fn read_text(path: &Path) -> Result<Option<String>, StateFileError> {
    match files::read(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(StateFileError::io(path, &error)),
    }
}

/// Gives when `path` was last written in epoch milliseconds, or none when it is gone.
///
/// Implements: rust-storage/task-locks
fn writing_ms(path: &Path) -> Option<i64> {
    let modified = files::modified(path).ok()?;
    Some(epoch_ms(modified))
}

/// Converts `time` to epoch milliseconds.
///
/// Implements: rust-storage/task-locks
fn epoch_ms(time: SystemTime) -> i64 {
    let duration = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

/// The error of an offset past the end of an event file.
///
/// Implements: rust-storage/event-files
fn offset_past_end() -> io::Error {
    io::Error::new(
        ErrorKind::InvalidInput,
        "offset is past the end of the event file",
    )
}
