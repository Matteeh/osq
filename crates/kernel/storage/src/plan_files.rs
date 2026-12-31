//! The plan files of one change folder: listing, reading, writing and deleting.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::files;
use crate::write::write_durable;

/// Why a plan file operation was refused.
#[derive(Debug)]
pub enum PlanFileError {
    /// The path lies outside the change folder.
    Outside(String),
    /// The file does not exist.
    Missing(String),
    /// The file system refused the operation.
    Io {
        /// The path the operation named.
        path: String,
        /// The operating system's error.
        source: io::Error,
    },
}

impl fmt::Display for PlanFileError {
    /// Writes the error's message naming the path.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Outside(path) => {
                write!(formatter, "path outside the change folder: {path}")
            }
            Self::Missing(path) => write!(formatter, "file not found: {path}"),
            Self::Io { path, source } => write!(formatter, "{path}: {source}"),
        }
    }
}

impl std::error::Error for PlanFileError {
    /// The error that caused this one.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Outside(_) | Self::Missing(_) => None,
        }
    }
}

/// Lists every regular plan file of `folder`, sorted by its `/`-separated path.
///
/// Links and the folder's own `.run/` are left out.
///
/// # Errors
///
/// Returns the file system error naming the path that could not be read.
///
/// Implements: rust-storage/plan-files
pub fn list_plan_files(folder: &Path) -> Result<Vec<String>, PlanFileError> {
    let mut files = Vec::new();
    collect_plan_files(folder, "", &mut files)?;
    files.sort();
    Ok(files)
}

/// Reads the plan file `path` of `folder` unchanged.
///
/// # Errors
///
/// Returns `Outside` for a refused path, `Missing` for a file that does not
/// exist, and `Io` for any other failure.
///
/// Implements: rust-storage/plan-files
pub fn read_plan_file(folder: &Path, path: &str) -> Result<String, PlanFileError> {
    let target = resolve_plan_file(folder, path)?;
    fs::read_to_string(target).map_err(|error| io_error(path, error))
}

/// Writes `text` to the plan file `path` of `folder` durably, making its folders.
///
/// # Errors
///
/// Returns `Outside` for a refused path, `Missing` for a missing file, and
/// `Io` for any other failure.
///
/// Implements: rust-storage/plan-files
pub fn write_plan_file(folder: &Path, path: &str, text: &str) -> Result<(), PlanFileError> {
    let target = resolve_plan_file(folder, path)?;
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|error| io_error(path, error))?;
    }
    write_durable(&target, text.as_bytes()).map_err(|error| io_error(path, error))
}

/// Deletes the plan file `path` of `folder`.
///
/// # Errors
///
/// Returns `Outside` for a refused path, `Missing` for a missing file, and
/// `Io` for any other failure.
///
/// Implements: rust-storage/plan-files
pub fn delete_plan_file(folder: &Path, path: &str) -> Result<(), PlanFileError> {
    let target = resolve_plan_file(folder, path)?;
    fs::remove_file(target).map_err(|error| io_error(path, error))
}

/// Reads every plan file of `folder`, by its path.
///
/// # Errors
///
/// Returns the failure of listing the folder or reading one of its files.
///
/// Implements: rust-storage/plan-file-sets
pub fn read_plan_files(folder: &Path) -> Result<BTreeMap<String, String>, PlanFileError> {
    let paths = list_plan_files(folder)?;
    let mut files = BTreeMap::new();
    for path in paths {
        let text = read_plan_file(folder, &path)?;
        files.insert(path, text);
    }
    Ok(files)
}

/// Makes the plan of `folder` exactly `files`, writing them all before deleting
/// the ones `files` leaves out.
///
/// # Errors
///
/// Returns `Outside` for any refused path before anything is written, and the
/// file system failure of reading, writing or deleting a file otherwise.
///
/// Implements: rust-storage/plan-file-sets
pub fn replace_plan_files(
    folder: &Path,
    files: &BTreeMap<String, String>,
) -> Result<(), PlanFileError> {
    for path in files.keys() {
        resolve_plan_file(folder, path)?;
    }
    let existing = list_plan_files(folder)?;
    for (path, text) in files {
        write_plan_file(folder, path, text)?;
    }
    for path in existing {
        if !files.contains_key(&path) {
            delete_plan_file(folder, &path)?;
        }
    }
    Ok(())
}

/// Says whether `folder` has no `.run/approved`.
///
/// Implements: rust-storage/plan-files
#[must_use]
pub fn awaits_approval(folder: &Path) -> bool {
    !files::exists(&folder.join(".run").join("approved"))
}

/// Whether `path` is syntactically safe inside a change folder.
fn is_safe_path(path: &str) -> bool {
    if path.contains('\\') || path.contains('\0') {
        return false;
    }
    let mut parts = path.split('/');
    let first = parts.next().unwrap_or_default();
    if first.is_empty() || first == "." || first == ".." || first.eq_ignore_ascii_case(".run") {
        return false;
    }
    parts.all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Maps an operation's file system error, with `NotFound` as `Missing`.
fn io_error(path: &str, error: io::Error) -> PlanFileError {
    if error.kind() == io::ErrorKind::NotFound {
        PlanFileError::Missing(path.to_owned())
    } else {
        PlanFileError::Io {
            path: path.to_owned(),
            source: error,
        }
    }
}

/// Maps a listing error naming the full path that failed.
fn list_error(path: &Path, error: io::Error) -> PlanFileError {
    PlanFileError::Io {
        path: path.display().to_string(),
        source: error,
    }
}

/// Turns `path` into the file it names inside `folder`, or refuses it.
fn resolve_plan_file(folder: &Path, path: &str) -> Result<PathBuf, PlanFileError> {
    if !is_safe_path(path) {
        return Err(PlanFileError::Outside(path.to_owned()));
    }
    let real_folder = fs::canonicalize(folder).map_err(|error| io_error(path, error))?;
    let mut current = folder.to_path_buf();
    for part in path.split('/') {
        current.push(part);
        if fs::symlink_metadata(&current).is_ok() {
            match fs::canonicalize(&current) {
                Ok(real) if real.starts_with(&real_folder) => {}
                _ => return Err(PlanFileError::Outside(path.to_owned())),
            }
        }
    }
    Ok(current)
}

/// Collects the regular files below `dir`, leaving out links and the root `.run`.
fn collect_plan_files(
    dir: &Path,
    prefix: &str,
    files: &mut Vec<String>,
) -> Result<(), PlanFileError> {
    let entries = fs::read_dir(dir).map_err(|error| list_error(dir, error))?;
    for entry in entries {
        let entry = entry.map_err(|error| list_error(dir, error))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if prefix.is_empty() && name.eq_ignore_ascii_case(".run") {
            continue;
        }
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|error| list_error(&path, error))?;
        let relative = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if kind.is_dir() {
            collect_plan_files(&path, &relative, files)?;
        } else if kind.is_file() {
            files.push(relative);
        }
    }
    Ok(())
}
