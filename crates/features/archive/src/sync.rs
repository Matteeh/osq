//! Taking the default branch into a worktree change's branch before archive.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{RegressionReason, SyncStopReason};
use osq_kernel_config::Config;
use osq_kernel_storage::{ChangeEntry, read_land_facts};
use osq_kernel_sync::{SyncKind, SyncOptions, SyncOutcome, SyncRequest, sync_change};
use osq_kernel_vcs::{GitVcs, Vcs};

use crate::{excerpt, regress};

/// The command every failure names.
const COMMAND: &str = "archive";

/// The archive folder under a tree's `openspec/changes/`.
const ARCHIVE: &str = "openspec/changes/archive";

/// The default branch when `vcs.defaultBranch` is unset.
const DEFAULT_BRANCH: &str = "main";

/// Syncs a worktree change with the default branch, giving whether it merged.
///
/// # Errors
///
/// Returns a `Failed` error for a config, git or sync failure. A `SyncStop`
/// also writes its record in the change folder before the error returns.
///
/// Implements: rust-archive/archive-sync
pub(crate) fn run(
    tree_root: &Path,
    entry: &ChangeEntry,
    config: &Config,
) -> Result<bool, FeatureError> {
    let vcs = GitVcs::new(tree_root).with_timeouts(&config.timeouts);
    let fallback = config
        .vcs
        .default_branch
        .as_deref()
        .unwrap_or(DEFAULT_BRANCH);
    let default_branch = vcs
        .default_branch(fallback)
        .map_err(|error| failed(error.to_string()))?;
    if stacked_missing(&vcs, entry, &default_branch)? {
        return Ok(false);
    }
    let request = SyncRequest {
        worktree: tree_root,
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
        Ok(SyncOutcome::AlreadySynced) => Ok(false),
        Ok(SyncOutcome::Synced { .. }) => Ok(true),
        Err(stop) => {
            let detail = excerpt::tail_verify_output(
                &stop.message,
                config.limits.marker_output_lines,
                config.limits.marker_line_chars,
            );
            let _ = regress::record_reason(&entry.path, regression(stop.reason), &detail);
            Err(failed(stop.message))
        }
    }
}

/// Whether any stacked folder is missing from the default branch's archive.
///
/// Implements: rust-archive/archive-sync
fn stacked_missing(
    vcs: &GitVcs,
    entry: &ChangeEntry,
    default_branch: &str,
) -> Result<bool, FeatureError> {
    let facts = read_land_facts(&entry.path);
    for folder in facts.stacked_on {
        let path = format!("{ARCHIVE}/{folder}");
        if !vcs
            .path_exists(default_branch, &path)
            .map_err(|error| failed(error.to_string()))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The regression reason that carries a sync stop reason.
///
/// Implements: rust-archive/archive-sync
fn regression(reason: SyncStopReason) -> RegressionReason {
    match reason {
        SyncStopReason::SyncConflict => RegressionReason::SyncConflict,
        SyncStopReason::RequirementChanged => RegressionReason::RequirementChanged,
        SyncStopReason::SyncVerifyRed => RegressionReason::SyncVerifyRed,
        SyncStopReason::SyncFailed => RegressionReason::SyncFailed,
    }
}

/// Builds a `Failed` error for the archive command.
///
/// Implements: rust-archive/archive-sync
fn failed(message: impl std::fmt::Display) -> FeatureError {
    FeatureError::failed(COMMAND, message.to_string())
}
