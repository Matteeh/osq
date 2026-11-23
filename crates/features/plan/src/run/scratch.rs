//! The scratch worktree a planner runs in, and the plan files copied back.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use osq_kernel_config::Config;
use osq_kernel_vcs::{GitVcs, Vcs, stacked_root};

/// The folder `.run` in a change folder is never copied either way.
const RUN: &str = ".run";

/// The scratch tree's path for one change folder.
///
/// It is `.planning/<folder>` in the folder that holds `stacked_root`'s folder.
///
/// Implements: rust-plan/plan-run-worker
#[must_use]
pub(crate) fn path(config: &Config, repo_root: &Path, folder: &str) -> PathBuf {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let stacked = stacked_root(&config.vcs, repo_root, Path::new(&home));
    let base = stacked.parent().unwrap_or(&stacked);
    base.join(".planning").join(folder)
}

/// Makes the scratch tree from the checkout's `HEAD` and copies the change
/// folder into it.
///
/// # Errors
///
/// Returns a message when a folder cannot be removed, git refuses the
/// worktree, or the change folder cannot be copied.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn make(
    config: &Config,
    repo_root: &Path,
    folder: &Path,
    name: &str,
) -> Result<PathBuf, String> {
    let scratch = path(config, repo_root, name);
    remove_folder(&scratch)?;
    let vcs = vcs(repo_root, config);
    vcs.worktree_prune().map_err(|error| error.to_string())?;
    let parent = scratch
        .parent()
        .ok_or_else(|| format!("cannot use {} as a scratch tree", scratch.display()))?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    let text = scratch
        .to_str()
        .ok_or_else(|| format!("{} is not a UTF-8 path", scratch.display()))?;
    vcs.worktree_add(text, "HEAD")
        .map_err(|error| error.to_string())?;
    if let Err(error) = replace_change(folder, &scratch.join("openspec").join("changes").join(name))
    {
        remove(config, repo_root, &scratch);
        return Err(error);
    }
    Ok(scratch)
}

/// Removes the scratch tree's folder and prunes git's worktree records.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn remove(config: &Config, repo_root: &Path, scratch: &Path) {
    let _ = fs::remove_dir_all(scratch);
    let _ = vcs(repo_root, config).worktree_prune();
}

/// Copies back every changed plan file and removes every plan file the
/// scratch tree lost.
///
/// # Errors
///
/// Returns a message when a file cannot be read, written or removed.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn copy_back(checkout: &Path, scratch: &Path) -> Result<Vec<String>, String> {
    let scratch_files = read_files(scratch)?;
    let checkout_files = read_files(checkout)?;
    let mut changed = Vec::new();
    for (relative, bytes) in &scratch_files {
        if checkout_files.get(relative) == Some(bytes) {
            continue;
        }
        write_file(&checkout.join(relative), bytes)?;
        changed.push(relative.clone());
    }
    for relative in checkout_files.keys() {
        if scratch_files.contains_key(relative) {
            continue;
        }
        fs::remove_file(checkout.join(relative))
            .map_err(|error| format!("cannot remove {relative}: {error}"))?;
        changed.push(relative.clone());
    }
    changed.sort();
    Ok(changed)
}

/// Replaces one change folder in the scratch tree with the checkout's files.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn replace_change(checkout: &Path, target: &Path) -> Result<(), String> {
    remove_folder(target)?;
    let files = read_files(checkout)?;
    for (relative, bytes) in files {
        write_file(&target.join(relative), &bytes)?;
    }
    Ok(())
}

/// Reads every file under `root` outside the root `.run` folder.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn read_files(root: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut files = BTreeMap::new();
    collect(root, "", &mut files)?;
    Ok(files)
}

/// Collects the files under one folder, skipping a root `.run` folder.
///
/// Implements: rust-plan/plan-run-worker
fn collect(
    folder: &Path,
    prefix: &str,
    files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot read {}: {error}", folder.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read {}: {error}", folder.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if prefix.is_empty() && name == RUN {
            continue;
        }
        let relative = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let path = entry.path();
        if entry
            .file_type()
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?
            .is_dir()
        {
            collect(&path, &relative, files)?;
            continue;
        }
        let bytes =
            fs::read(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        files.insert(relative, bytes);
    }
    Ok(())
}

/// Writes one file under `path`, creating its folders.
///
/// Implements: rust-plan/plan-run-worker
fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Removes a folder, treating a missing one as already removed.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn remove_folder(path: &Path) -> Result<(), String> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
    }
}

/// The git at the repository's top level, with the config's timeouts.
///
/// Implements: rust-plan/plan-run-worker
fn vcs(repo_root: &Path, config: &Config) -> GitVcs {
    GitVcs::new(repo_root).with_timeouts(&config.timeouts)
}
