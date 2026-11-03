//! Withdrawing a stacked approval: restore its draft and remove the stacked tree.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use osq_core::FeatureError;
use osq_kernel_config::Config;
use osq_kernel_vcs::{GitVcs, Vcs, stacked_root};

use super::failed;

/// The `.run/` entries a restored draft keeps, as TypeScript's `restoreStackedDraft` does.
const KEEP: [&str; 2] = ["manifest.json", "plan.jsonl"];

/// The folders directly under the stacked approvals root, or none when the
/// home is unset or the root cannot be read.
///
/// # Errors
///
/// Returns a `Failed` error for `command` with the display of a git error.
///
/// Implements: rust-approve/stacked-rejection
pub(crate) fn folders(
    root: &Path,
    config: &Config,
    vcs: &GitVcs,
    command: &str,
) -> Result<Vec<PathBuf>, FeatureError> {
    let Some(home) = std::env::var_os("HOME") else {
        return Ok(Vec::new());
    };
    let repo = vcs
        .root()
        .map_err(|error| failed_as(command, &error.to_string()))?
        .unwrap_or_else(|| root.to_path_buf());
    let stacked = stacked_root(&config.vcs, &repo, Path::new(&home));
    let Ok(entries) = fs::read_dir(&stacked) else {
        return Ok(Vec::new());
    };
    Ok(entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect())
}

/// Builds a failed error for `command` with `message`.
///
/// Implements: rust-approve/stacked-rejection
fn failed_as(command: &str, message: &str) -> FeatureError {
    FeatureError::failed(command, message)
}

/// Restores a stacked change as a checkout draft and removes its stacked tree.
///
/// # Errors
///
/// Returns a `Failed` error with the command `reject` for every file failure.
///
/// Implements: rust-approve/stacked-rejection
pub(crate) fn withdraw(root: &Path, stacked: &Path, folder: &str) -> Result<(), FeatureError> {
    let target = root.join("openspec").join("changes").join(folder);
    let source = stacked.join("openspec").join("changes").join(folder);
    remove(&target).map_err(|error| fail(&error))?;
    copy(&source, &target).map_err(|error| fail(&error))?;
    prune(&target.join(".run")).map_err(|error| fail(&error))?;
    remove(stacked).map_err(|error| fail(&error))
}

/// Turns one file error into a failed rejection.
///
/// Implements: rust-approve/stacked-rejection
fn fail(error: &io::Error) -> FeatureError {
    failed(error.to_string())
}

/// Removes every `.run/` entry the restored draft does not keep.
///
/// Implements: rust-approve/stacked-rejection
fn prune(run: &Path) -> io::Result<()> {
    let Ok(entries) = fs::read_dir(run) else {
        return Ok(());
    };
    for entry in entries {
        let entry = entry?;
        if keep(&entry.file_name()) {
            continue;
        }
        remove(&entry.path())?;
    }
    Ok(())
}

/// Whether a `.run/` entry name is one a restored draft keeps.
///
/// Implements: rust-approve/stacked-rejection
fn keep(name: &OsStr) -> bool {
    KEEP.iter().any(|kept| name == OsStr::new(kept))
}

/// Removes a file or folder, treating a missing path as nothing to remove.
///
/// Implements: rust-approve/stacked-rejection
fn remove(path: &Path) -> io::Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path)
    } else if path.exists() {
        fs::remove_file(path)
    } else {
        Ok(())
    }
}

/// Copies the folder `from` into the new folder `to`.
///
/// Implements: rust-approve/stacked-rejection
fn copy(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
