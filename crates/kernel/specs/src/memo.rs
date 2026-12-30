//! Remembering the value built from a file until the file changes.

use std::collections::BTreeMap;
use std::fs::{self, Metadata};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long a file must rest before its change time is trusted.
const SETTLED: Duration = Duration::from_secs(2);

/// The file metadata that identifies one version of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    /// The file's size in bytes.
    size: u64,
    /// The file's inode number.
    inode: u64,
    /// The seconds part of the modification time.
    modified_secs: i64,
    /// The nanoseconds part of the modification time.
    modified_nanos: i64,
    /// The seconds part of the change time.
    changed_secs: i64,
    /// The nanoseconds part of the change time.
    changed_nanos: i64,
}

impl Stamp {
    /// Takes the stamp of a file's metadata.
    fn of(metadata: &Metadata) -> Self {
        Self {
            size: metadata.size(),
            inode: metadata.ino(),
            modified_secs: metadata.mtime(),
            modified_nanos: metadata.mtime_nsec(),
            changed_secs: metadata.ctime(),
            changed_nanos: metadata.ctime_nsec(),
        }
    }

    /// Whether the file's change time is at least two seconds ago.
    fn settled(&self) -> bool {
        let changed = UNIX_EPOCH
            + Duration::new(
                u64::try_from(self.changed_secs).unwrap_or_default(),
                u32::try_from(self.changed_nanos).unwrap_or_default(),
            );
        SystemTime::now().duration_since(changed + SETTLED).is_ok()
    }
}

/// A memo of the values built from files, keyed by path.
///
/// The memo is a cache: a new process starts empty and gives the same answers.
pub struct FileMemo<T> {
    /// The remembered values and the stamp each was built from.
    values: Mutex<BTreeMap<PathBuf, (Stamp, T)>>,
}

impl<T> FileMemo<T> {
    /// Creates an empty memo.
    ///
    /// Implements: rust-specs/remembered-files
    #[must_use]
    pub const fn new() -> Self {
        Self {
            values: Mutex::new(BTreeMap::new()),
        }
    }
}

impl<T> Default for FileMemo<T> {
    /// Creates an empty memo.
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> FileMemo<T> {
    /// Reads a file and returns the value built from its text.
    ///
    /// When the file's metadata matches the remembered stamp, the remembered
    /// value is returned without reading the file again.
    ///
    /// # Errors
    ///
    /// Returns the error from reading the file's metadata or text.
    ///
    /// Implements: rust-specs/remembered-files
    pub fn read(&self, path: &Path, build: impl FnOnce(&str) -> T) -> io::Result<T> {
        let metadata = fs::metadata(path)?;
        let stamp = Stamp::of(&metadata);
        {
            let values = self.values.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((cached, value)) = values.get(path)
                && *cached == stamp
            {
                return Ok(value.clone());
            }
        }
        let text = fs::read_to_string(path)?;
        let value = build(&text);
        if stamp.settled() {
            let mut values = self.values.lock().unwrap_or_else(PoisonError::into_inner);
            values.insert(path.to_path_buf(), (stamp, value.clone()));
        }
        Ok(value)
    }
}
