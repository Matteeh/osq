//! Moving the state a project keeps in files into a new database.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::commits::FOLDER;
use crate::files::{Database, is_working, paths_on_disk};
use crate::read::list_changes;

/// How much an import moved.
///
/// Implements: rust-storage/state-import
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImportCount {
    /// The changes that have state.
    pub changes: usize,
    /// The files read, streams included.
    pub files: usize,
}

/// Why an import stopped, with the file it stopped at.
///
/// Implements: rust-storage/state-import
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportError {
    /// The file or folder.
    pub file: PathBuf,
    /// What went wrong with it.
    pub message: String,
}

impl fmt::Display for ImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.file.display(), self.message)
    }
}

impl std::error::Error for ImportError {}

/// Reads the state files of `project` into a new database at `file`, and then
/// compares each with what the database gives back.
///
/// The project's files stay as they are.
///
/// # Errors
///
/// Returns the first file that cannot be read or written or that comes back
/// with other bytes. The new database is then removed.
///
/// Implements: rust-storage/state-import
pub fn import_state(project: &Path, file: &Path) -> Result<ImportCount, ImportError> {
    let database = Database::create(file).map_err(|error| stopped(file, &error))?;
    let mut folders = vec![(String::new(), project.join("openspec").join(".run"))];
    for change in list_changes(project) {
        folders.push((change.folder, change.path.join(".run")));
    }
    let copied = database
        .together(|| Ok(copy_all(&database, &folders)))
        .unwrap_or_else(|error| Err(stopped(file, &error)));
    if copied.is_err() {
        database.discard();
    }
    copied
}

/// Copies the state in each of `folders`, a change's name and its `.run/`.
fn copy_all(
    database: &Database,
    folders: &[(String, PathBuf)],
) -> Result<ImportCount, ImportError> {
    let mut count = ImportCount::default();
    let mut names = BTreeSet::new();
    for (change, folder) in folders {
        if !names.insert(change) {
            let error = io::Error::other("two changes have this name");
            return Err(stopped(folder.parent().unwrap_or(folder), &error));
        }
        let mut paths = paths_on_disk(folder).map_err(|error| stopped(folder, &error))?;
        paths.retain(|path| !is_working(path));
        for path in &paths {
            let file = folder.join(path);
            copy(database, change, path, &file).map_err(|error| stopped(&file, &error))?;
        }
        count.files += paths.len();
        count.changes += usize::from(!paths.is_empty() && !change.is_empty());
    }
    Ok(count)
}

/// Copies one file and reads it back.
fn copy(database: &Database, change: &str, path: &str, file: &Path) -> io::Result<()> {
    let bytes = fs::read(file)?;
    database.write(change, path, &bytes, fs::metadata(file)?.modified()?)?;
    if database.read(change, path)? != bytes {
        return Err(io::Error::other("the database gives other bytes back"));
    }
    if path.starts_with("done/") || path.starts_with("dead/") {
        // Files were committed with their task, so the task's commit was made.
        database.write(change, &format!("{FOLDER}/{path}"), b"", SystemTime::now())?;
    }
    Ok(())
}

/// The error of `file`.
fn stopped(file: &Path, error: &io::Error) -> ImportError {
    ImportError {
        file: file.to_path_buf(),
        message: error.to_string(),
    }
}
