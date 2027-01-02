//! Writing every stored file of a project and its changes into a folder.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{
    ChangeEntry, Location, StoredFile, stored_change_files, stored_project_files,
};

use crate::changes;

/// Writes the project and every change into `folder`, returning the summary
/// line.
///
/// # Errors
///
/// Returns the refusal when `folder` is not a new or empty folder, the read
/// error when a stored file cannot be read, and the write error when one cannot
/// be written.
///
/// Implements: rust-export/exported-files
pub(crate) fn run(root: &Path, folder: &str) -> Result<String, String> {
    let target = prepare(root, folder)?;
    let listed = changes::list(root)?;
    let mut files = 0usize;
    let project = stored_project_files(root).map_err(|error| format!("cannot read {error}"))?;
    files += write_all(&target, Path::new(""), &project)?;
    for change in &listed {
        let stored =
            stored_change_files(&change.path).map_err(|error| format!("cannot read {error}"))?;
        let base = change_folder(change);
        files += write_all(&target, &base, &stored)?;
    }
    Ok(summary(listed.len(), files, folder))
}

/// Refuses a used or non-folder path, creates a missing folder, and returns it.
fn prepare(root: &Path, folder: &str) -> Result<PathBuf, String> {
    let path = root.join(folder);
    if path.exists() {
        let metadata =
            fs::metadata(&path).map_err(|error| format!("cannot use {folder}: {error}"))?;
        if !metadata.is_dir() {
            return Err(format!("cannot use {folder}: not a folder"));
        }
        let mut entries =
            fs::read_dir(&path).map_err(|error| format!("cannot use {folder}: {error}"))?;
        if entries.next().is_some() {
            return Err(format!("{folder} is not empty; name a new folder"));
        }
        return Ok(path);
    }
    fs::create_dir_all(&path).map_err(|error| format!("cannot use {folder}: {error}"))?;
    Ok(path)
}

/// The change's path under the export's `openspec/changes/`.
fn change_folder(change: &ChangeEntry) -> PathBuf {
    let changes = Path::new("openspec").join("changes");
    match change.location {
        Location::Active => changes.join(&change.folder),
        Location::Archived => changes.join("archive").join(&change.folder),
        Location::Rejected => changes.join("rejected").join(&change.folder),
    }
}

/// Writes every file below `base` under `target`, returning the file count.
fn write_all(target: &Path, base: &Path, files: &[StoredFile]) -> Result<usize, String> {
    for file in files {
        write_file(target, &base.join(&file.path), &file.bytes)?;
    }
    Ok(files.len())
}

/// Writes one file under `target`, naming the file when it cannot be written.
fn write_file(target: &Path, relative: &Path, bytes: &[u8]) -> Result<(), String> {
    let path = target.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    }
    fs::write(&path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// The line `export` prints after writing the files.
fn summary(changes: usize, files: usize, folder: &str) -> String {
    format!(
        "Exported {changes} {} and {files} {} to {folder}\n",
        plural(changes, "change", "changes"),
        plural(files, "file", "files"),
    )
}

/// One word when `count` is one, otherwise the plural word.
pub(crate) fn plural(count: usize, one: &'static str, many: &'static str) -> &'static str {
    if count == 1 { one } else { many }
}
