//! Replacing a small state file durably and appending a whole line.

use std::ffi::OsString;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Appends `line` and its newline to the file at `path`, whole and synced.
///
/// The line and its `\n` go to the file in one `write` call, and the file is
/// then synced, so a reader sees the old lines or all of the new one. The
/// file is created when missing, but no folder is. A line holding `\n` is
/// refused before the file is touched.
///
/// # Errors
///
/// Returns `ErrorKind::InvalidInput` for a line that holds a newline,
/// `ErrorKind::WriteZero` when the write takes fewer bytes than given, and
/// otherwise the error of the step that failed: opening, writing or syncing
/// the file.
///
/// Implements: rust-storage/line-append
pub fn append_line(path: &Path, line: &str) -> io::Result<()> {
    if line.contains('\n') {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "a line appended to a file must not hold a newline",
        ));
    }
    let mut bytes = line.as_bytes().to_vec();
    bytes.push(b'\n');
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)?;
    let written = file.write(&bytes)?;
    if written != bytes.len() {
        return Err(io::Error::new(
            ErrorKind::WriteZero,
            "the write took fewer bytes than given",
        ));
    }
    file.sync_data()
}

/// Replaces the file at `path` with `bytes`, so a crash leaves the old file
/// or the new one.
///
/// The bytes go to `.<file name>.<pid>-<n>.tmp` in the same folder, a name no
/// other write uses, so two writers of one file never take each other's
/// bytes. That file is synced and renamed over `path`. On Unix the folder is
/// synced too. No folder is created. A failed step returns its error, and the
/// temporary file is removed when the rename did not happen.
///
/// # Errors
///
/// Returns the error of the step that failed: writing or syncing the
/// temporary file, renaming it over `path`, or syncing the folder.
///
/// Implements: rust-storage/durable-write
pub fn write_durable(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temporary = temporary_path(path);
    let result = write_then_replace(path, &temporary, bytes);
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// How many durable writes this process started.
static WRITES: AtomicU64 = AtomicU64::new(0);

/// A temporary path beside `path` that no other write uses.
fn temporary_path(path: &Path) -> PathBuf {
    let mut temporary = OsString::from(".");
    temporary.push(path.file_name().unwrap_or_default());
    let write = WRITES.fetch_add(1, Ordering::Relaxed);
    temporary.push(format!(".{}-{write}.tmp", std::process::id()));
    path.with_file_name(temporary)
}

/// Writes the temporary file, renames it, and syncs the folder.
fn write_then_replace(path: &Path, temporary: &Path, bytes: &[u8]) -> io::Result<()> {
    {
        let mut file = fs::File::create(temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    fs::rename(temporary, path)?;
    #[cfg(unix)]
    {
        let folder = std::path::absolute(path)?
            .parent()
            .map_or_else(|| PathBuf::from("/"), Path::to_path_buf);
        fs::File::open(folder)?.sync_all()?;
    }
    Ok(())
}
