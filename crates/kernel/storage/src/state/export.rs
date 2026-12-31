//! Giving every file of a change or a project for a copy that leaves osq.
//!
//! Implements: rust-storage/stored-files

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::StateFileError;
use super::watch::unread;

/// One stored file: its path with `/` between names, and its bytes.
///
/// Implements: rust-storage/stored-files
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredFile {
    /// The path below the folder that was asked for, with `/` between names.
    pub path: String,
    /// The file's bytes.
    pub bytes: Vec<u8>,
}

/// Gives every stored file under `folder`, sorted by path.
///
/// Files that belong to a run on this machine directly under the change's own
/// `.run/` are left out.
///
/// # Errors
///
/// Returns an error naming the folder, folder entry or file that cannot be
/// read.
///
/// Implements: rust-storage/stored-files
pub fn stored_change_files(folder: &Path) -> Result<Vec<StoredFile>, StateFileError> {
    let entries = fs::read_dir(folder).map_err(|error| unread(folder, &error))?;
    let mut files = Vec::new();
    collect_entries(folder, "", excluded_change_path, entries, &mut files)?;
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(files)
}

/// Gives `openspec/queue.md` and every file under `openspec/.run/`, sorted by
/// path.
///
/// Files that belong to a run on this machine directly under `openspec/.run/`
/// are left out. Either place may be missing.
///
/// # Errors
///
/// Returns an error naming the folder or file that cannot be read.
///
/// Implements: rust-storage/stored-files
pub fn stored_project_files(project: &Path) -> Result<Vec<StoredFile>, StateFileError> {
    let mut files = Vec::new();
    let queue = project.join("openspec").join("queue.md");
    match fs::read(&queue) {
        Ok(bytes) => files.push(StoredFile {
            path: "openspec/queue.md".to_owned(),
            bytes,
        }),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(unread(&queue, &error)),
    }
    let run = project.join("openspec").join(".run");
    match fs::read_dir(&run) {
        Ok(entries) => {
            collect_entries(
                &run,
                "openspec/.run",
                excluded_project_path,
                entries,
                &mut files,
            )?;
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(unread(&run, &error)),
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(files)
}

/// Collects every stored file below `dir`, whose path starts with `prefix`.
///
/// Implements: rust-storage/stored-files
fn collect_entries(
    dir: &Path,
    prefix: &str,
    excluded: fn(&str) -> bool,
    entries: fs::ReadDir,
    files: &mut Vec<StoredFile>,
) -> Result<(), StateFileError> {
    for entry in entries {
        let entry = entry.map_err(|error| unread(dir, &error))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = stored_path(prefix, &name);
        if excluded(&path) {
            continue;
        }
        let full = entry.path();
        let kind = entry.file_type().map_err(|error| unread(&full, &error))?;
        if kind.is_dir() {
            let children = fs::read_dir(&full).map_err(|error| unread(&full, &error))?;
            collect_entries(&full, &path, excluded, children, files)?;
        } else {
            let bytes = fs::read(&full).map_err(|error| unread(&full, &error))?;
            files.push(StoredFile { path, bytes });
        }
    }
    Ok(())
}

/// Joins a stored path's prefix and one name with `/`.
///
/// Implements: rust-storage/stored-files
fn stored_path(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_owned()
    } else {
        format!("{prefix}/{name}")
    }
}

/// Whether `path` is one of the run's files directly under a change's `.run/`.
///
/// Implements: rust-storage/stored-files
fn excluded_change_path(path: &str) -> bool {
    path.strip_prefix(".run/").is_some_and(is_run_bookkeeping)
}

/// Whether `path` is one of the run's files directly under `openspec/.run/`.
///
/// Implements: rust-storage/stored-files
fn excluded_project_path(path: &str) -> bool {
    path.strip_prefix("openspec/.run/")
        .is_some_and(is_run_bookkeeping)
}

/// Whether a path below a `.run/` names one of the run's own files.
///
/// Implements: rust-storage/stored-files
fn is_run_bookkeeping(rest: &str) -> bool {
    matches!(
        rest.split('/').next(),
        Some("delivery.lock" | "logs" | "output" | "running" | ".gitignore")
    )
}
