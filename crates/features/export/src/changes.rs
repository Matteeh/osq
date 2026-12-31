//! Listing every change an export writes, across the project's trees.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_config::{Config, load_config};
use osq_kernel_storage::{
    ChangeEntry, TreeCandidate, change_trees, list_changes, list_tree_changes,
};
use osq_kernel_vcs::{GitVcs, Vcs, Worktree, project_git_root, stacked_root};

/// Lists the changes of `root`, or of its checkout, worktrees and stacked
/// approvals when git is on.
///
/// # Errors
///
/// Returns the text of the config, git root or worktree-list error.
///
/// Implements: rust-export/exported-files
pub(crate) fn list(root: &Path) -> Result<Vec<ChangeEntry>, String> {
    let config = load_config(root).map_err(|error| error.to_string())?;
    let repo = project_git_root(root, &config).map_err(|error| error.to_string())?;
    let Some(repo) = repo else {
        return Ok(list_changes(root));
    };
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let worktrees = vcs.worktree_list().map_err(|error| error.to_string())?;
    let candidates: Vec<TreeCandidate> = worktrees.iter().map(candidate).collect();
    let stacked = stacked_folders(&config, &repo);
    Ok(list_tree_changes(&change_trees(
        root,
        &candidates,
        &stacked,
    )))
}

/// Turns one git worktree into a tree candidate for storage.
fn candidate(worktree: &Worktree) -> TreeCandidate {
    TreeCandidate {
        path: PathBuf::from(&worktree.path),
        branch: worktree.branch.clone(),
    }
}

/// The folders directly under the stacked approvals root, or none when `HOME`
/// is unset or the root cannot be read.
fn stacked_folders(config: &Config, repo: &Path) -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("HOME") else {
        return Vec::new();
    };
    let stacked = stacked_root(&config.vcs, repo, Path::new(&home));
    let Ok(entries) = fs::read_dir(&stacked) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect()
}
