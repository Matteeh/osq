//! File reads and writes for the scaffold's thin orchestration.

use std::fs;
use std::path::Path;

use osq_core::FeatureError;

use crate::result::Scaffold;

/// Whether `path` exists.
pub(crate) fn exists(path: &Path) -> bool {
    fs::metadata(path).is_ok()
}

/// Reads `path` as text, absent when it cannot be read.
pub(crate) fn read_text(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

/// Creates `path` and its missing folders.
///
/// # Errors
///
/// Returns a `Failed` init error naming the path when creation fails.
pub(crate) fn create_dir(path: &Path) -> Result<(), FeatureError> {
    fs::create_dir_all(path).map_err(|error| write_error(path, &error))
}

/// Writes `text` to `path`, creating its folders.
///
/// # Errors
///
/// Returns a `Failed` init error naming the path when writing fails.
pub(crate) fn write_file(path: &Path, text: &str) -> Result<(), FeatureError> {
    if let Some(parent) = path.parent() {
        create_dir(parent)?;
    }
    fs::write(path, text).map_err(|error| write_error(path, &error))
}

/// The error `init` reports for a failed write.
fn write_error(path: &Path, error: &std::io::Error) -> FeatureError {
    FeatureError::failed("init", format!("Cannot write {}: {error}", path.display()))
}

/// Writes a file, or refreshes it from a template when `refresh` is set.
///
/// # Errors
///
/// Returns a `Failed` init error when a read or write fails.
pub(crate) fn write_or_refresh(
    root: &Path,
    relative: &str,
    text: &str,
    refresh: bool,
    result: &mut Scaffold,
) -> Result<(), FeatureError> {
    let path = root.join(relative);
    if !exists(&path) {
        write_file(&path, text)?;
        result.created_files.push(relative.to_owned());
        return Ok(());
    }
    if !refresh {
        result.existing_files.push(relative.to_owned());
        return Ok(());
    }
    let current = fs::read(&path).map_err(|error| write_error(&path, &error))?;
    if current == text.as_bytes() {
        result.current_files.push(relative.to_owned());
        return Ok(());
    }
    write_file(&path, text)?;
    result.refreshed_files.push(relative.to_owned());
    Ok(())
}

/// Whether `dir` holds a Markdown file besides `README.md` and `except`.
pub(crate) fn has_other_markdown(dir: &Path, except: &str) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(Result::ok).any(|entry| {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        entry.file_type().is_ok_and(|kind| kind.is_file())
            && name.ends_with(".md")
            && name != "README.md"
            && name != except
    })
}
