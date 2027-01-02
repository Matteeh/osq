//! Holding a change's lock file and keeping its bookkeeping out of git.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::ChangeState;
use crate::files;

/// The ignore rules osq writes into a change's `.run` folder.
const RUN_GITIGNORE: &str = "/.gitignore\n/delivery.lock\n/delivered/\n.*.tmp\n";

/// A change's open lock file; dropping it frees the lock.
///
/// Implements: rust-storage/change-lock-file
#[derive(Debug)]
pub struct ChangeLockFile {
    /// The open lock file; dropping it releases the lock.
    file: File,
}

impl ChangeState {
    /// Opens `.run/delivery.lock` without truncating it.
    ///
    /// Creates the lock file, the `.run/` folder and its `.gitignore` when
    /// they are missing. It never creates the change folder itself.
    ///
    /// # Errors
    ///
    /// Returns the error of creating the folder or ignore file, or of opening
    /// the lock file.
    ///
    /// Implements: rust-storage/change-lock-file
    pub fn open_lock(&self) -> io::Result<ChangeLockFile> {
        let run = self.folder().join(".run");
        match fs::create_dir(&run) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
        ensure_ignored(&run)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(run.join("delivery.lock"))?;
        Ok(ChangeLockFile { file })
    }
}

impl ChangeLockFile {
    /// Tries once to take the exclusive lock, writing `holder` when it is free.
    ///
    /// # Errors
    ///
    /// Returns the error of locking, truncating or writing the lock file.
    ///
    /// Implements: rust-storage/change-lock-file
    pub fn try_hold(&mut self, holder: &str) -> io::Result<bool> {
        match self.file.try_lock() {
            Ok(()) => {
                self.replace_text(holder)?;
                Ok(true)
            }
            Err(TryLockError::WouldBlock) => Ok(false),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    /// Gives the lock file's text, or nothing when it cannot be read.
    ///
    /// Implements: rust-storage/change-lock-file
    #[must_use]
    pub fn holder(&mut self) -> Option<String> {
        self.file.seek(SeekFrom::Start(0)).ok()?;
        let mut text = String::new();
        self.file.read_to_string(&mut text).ok()?;
        Some(text)
    }

    /// Replaces the lock file's text with `holder` in full.
    ///
    /// Implements: rust-storage/change-lock-file
    fn replace_text(&mut self, holder: &str) -> io::Result<()> {
        self.file.set_len(0)?;
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(holder.as_bytes())
    }
}

/// Writes the change's `.run/.gitignore` when it is missing.
///
/// Implements: rust-storage/change-lock-file
fn ensure_ignored(run: &Path) -> io::Result<()> {
    let path = run.join(".gitignore");
    if path.exists() {
        return Ok(());
    }
    let rules = if files::is_in_database(run) {
        "*\n"
    } else {
        RUN_GITIGNORE
    };
    fs::write(path, rules)
}
