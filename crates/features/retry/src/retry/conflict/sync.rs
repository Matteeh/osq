//! Taking the default branch into a change whose conflict every task owns.

use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_config::Config;
use osq_kernel_sync::{
    SyncKind, SyncOptions, SyncOutcome, SyncRequest, sync_change_taking_default,
};
use osq_kernel_vcs::{GitVcs, append_tree_record};

use super::super::{text, time};
use super::stop;

/// Runs the resolving sync, returning whether the reaction should reopen tasks.
///
/// A stop is recorded here; the reaction then reopens nothing.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when the stop cannot be
/// recorded or the sync commit cannot be recorded.
///
/// Implements: rust-retry/conflict-reaction
pub(super) fn take(
    tree: &Path,
    change: &Path,
    folder: &str,
    default: &str,
    config: &Config,
    paths: &[String],
) -> Result<bool, FeatureError> {
    let request = SyncRequest {
        worktree: tree,
        folder,
        kind: SyncKind::Active,
        default_branch: default,
        settings: &config.vcs,
        timeouts: &config.timeouts,
        limits: &config.limits,
        options: SyncOptions {
            records: false,
            verify: false,
            tasks: None,
        },
    };
    match sync_change_taking_default(&request, paths) {
        Ok(SyncOutcome::AlreadySynced) => Ok(true),
        Ok(SyncOutcome::Synced { .. }) => {
            record_commit(tree, config)?;
            Ok(true)
        }
        Err(stop) => {
            stop::record(change, stop.reason, &stop.message)?;
            Ok(false)
        }
    }
}

/// Records one `commit` line for `tree`, as an approval's sync does.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when git cannot name the
/// tree record's path.
///
/// Implements: rust-retry/conflict-reaction
fn record_commit(tree: &Path, config: &Config) -> Result<(), FeatureError> {
    let path = GitVcs::new(tree)
        .with_timeouts(&config.timeouts)
        .tree_record_path()
        .map_err(|error| text::failed(error.to_string()))?;
    if let Some(path) = path {
        append_tree_record(&path, &time::format_utc(time::now_ms()), "commit", tree);
    }
    Ok(())
}
