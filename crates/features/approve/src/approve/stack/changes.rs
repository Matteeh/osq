//! Listing the changes held by the root, its worktrees and its stacked approvals.

use std::path::{Path, PathBuf};

use osq_kernel_config::Config;
use osq_kernel_storage::{ChangeEntry, TreeCandidate, change_trees, list_tree_changes};
use osq_kernel_vcs::{GitVcs, Vcs};

/// Every change folder of the root, its worktrees and its stacked approvals.
///
/// Implements: rust-approve/stacked-approval
pub(super) fn list(
    root: &Path,
    config: &Config,
    vcs: &GitVcs,
) -> Result<Vec<ChangeEntry>, osq_core::FeatureError> {
    let candidates = vcs
        .worktree_list()
        .map_err(|error| failed("approve", &error.to_string()))?
        .into_iter()
        .map(candidate)
        .collect::<Vec<TreeCandidate>>();
    let stacked = stacked_folders(root, config, vcs, "approve")?;
    Ok(list_tree_changes(&change_trees(
        root,
        &candidates,
        &stacked,
    )))
}

/// Turns one git worktree into a tree candidate.
///
/// Implements: rust-approve/stacked-approval
fn candidate(worktree: osq_kernel_vcs::Worktree) -> TreeCandidate {
    TreeCandidate {
        path: PathBuf::from(worktree.path),
        branch: worktree.branch,
    }
}

/// The folders directly under the stacked approvals root, or none when the
/// home is unset or the root cannot be read.
///
/// Implements: rust-approve/stacked-approval
pub(crate) fn stacked_folders(
    root: &Path,
    config: &Config,
    vcs: &GitVcs,
    command: &str,
) -> Result<Vec<PathBuf>, osq_core::FeatureError> {
    crate::reject::stacked::folders(root, config, vcs, command)
}

/// Builds a failed error for `command` with `message`.
fn failed(command: &str, message: &str) -> osq_core::FeatureError {
    osq_core::FeatureError::failed(command, message)
}
