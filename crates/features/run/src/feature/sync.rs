//! Taking the default branch into a worktree change's branch before a spawn.

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{RegressionReason, SyncStopReason};
use osq_kernel_config::Config;
use osq_kernel_storage::{ChangeEntry, read_land_facts};
use osq_kernel_sync::{SyncKind, SyncOptions, SyncRequest, sync_change};
use osq_kernel_vcs::{GitVcs, Vcs};

use super::halt;

/// The default branch the sync takes in when the config names none.
const DEFAULT_BRANCH: &str = "main";

/// Syncs a worktree change before its first task or a retried attempt.
///
/// # Errors
///
/// Returns a `Failed` error after recording a halt for a `SyncStop`, and when a
/// git read the sync needs fails.
///
/// Implements: rust-run/run-sync
pub(crate) fn run(
    root: &Path,
    entry: &ChangeEntry,
    config: &Config,
    attempt: u64,
) -> Result<(), FeatureError> {
    if !should_sync(entry, attempt) {
        return Ok(());
    }
    let fallback = config
        .vcs
        .default_branch
        .as_deref()
        .unwrap_or(DEFAULT_BRANCH);
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let default_branch = vcs
        .default_branch(fallback)
        .map_err(|error| failed(error.to_string()))?;
    if waits_for_dependency(&vcs, entry, &default_branch)? {
        return Ok(());
    }
    let request = SyncRequest {
        worktree: root,
        folder: &entry.folder,
        kind: SyncKind::Active,
        default_branch: &default_branch,
        settings: &config.vcs,
        timeouts: &config.timeouts,
        limits: &config.limits,
        options: SyncOptions {
            records: false,
            verify: true,
            tasks: None,
        },
    };
    match sync_change(&request) {
        Ok(_) => Ok(()),
        Err(stop) => {
            let reason = regression(stop.reason);
            halt::record(&entry.path, reason, &stop.message, config)?;
            Err(halt::failure(&entry.folder, reason))
        }
    }
}

/// Whether no task is done yet, or the task being run is a retried attempt.
///
/// Implements: rust-run/run-sync
fn should_sync(entry: &ChangeEntry, attempt: u64) -> bool {
    attempt > 1 || !any_done(entry)
}

/// Whether the change's `.run/done` holds a task-number marker.
///
/// Implements: rust-run/run-sync
fn any_done(entry: &ChangeEntry) -> bool {
    let dir = entry.path.join(".run").join("done");
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(Result::ok).any(|entry| {
        entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.parse::<u64>().is_ok())
    })
}

/// Whether an awaited dependency's archive is missing from the default branch.
///
/// # Errors
///
/// Returns a `Failed` error when the default branch cannot be read.
///
/// Implements: rust-run/run-sync
fn waits_for_dependency(
    vcs: &GitVcs,
    entry: &ChangeEntry,
    default_branch: &str,
) -> Result<bool, FeatureError> {
    for folder in read_land_facts(&entry.path).stacked_on {
        let path = format!("openspec/changes/archive/{folder}");
        if !vcs
            .path_exists(default_branch, &path)
            .map_err(|error| failed(error.to_string()))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The regression reason that carries a sync stop's reason.
///
/// Implements: rust-run/run-sync
fn regression(reason: SyncStopReason) -> RegressionReason {
    match reason {
        SyncStopReason::SyncConflict => RegressionReason::SyncConflict,
        SyncStopReason::RequirementChanged => RegressionReason::RequirementChanged,
        SyncStopReason::SyncVerifyRed => RegressionReason::SyncVerifyRed,
        SyncStopReason::SyncFailed => RegressionReason::SyncFailed,
    }
}

/// Builds the failed error for a sync step that could not read git.
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
