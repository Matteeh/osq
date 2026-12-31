//! Finding the active and archived change a query names.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{FeatureError, parse_change_id};
use osq_kernel_config::Config;
use osq_kernel_storage::{
    ChangeEntry, ChangeLookupError, ChangeTree, Location, TreeCandidate, change_trees,
    changes_named, find_change, list_changes, list_tree_changes,
};
use osq_kernel_vcs::{GitVcs, Vcs, Worktree, stacked_root};

use super::text;

/// A change folder and the tree that holds it.
pub(crate) struct Located {
    /// The change folder.
    pub(crate) entry: ChangeEntry,
    /// The tree that holds it.
    pub(crate) tree: ChangeTree,
}

/// A project's trees and every change folder they hold.
pub(crate) struct Trees {
    /// Every tree, the project root's own first.
    pub(crate) all: Vec<ChangeTree>,
    /// The folders directly under the stacked approvals root.
    pub(crate) stacked: Vec<PathBuf>,
    /// Every change folder, each from the tree that owns it.
    pub(crate) entries: Vec<ChangeEntry>,
}

impl Trees {
    /// Whether `tree` is a git worktree: it names a folder and is not stacked.
    ///
    /// Implements: rust-retry/plan-edits-refusal
    pub(crate) fn is_git_worktree(&self, tree: &ChangeTree) -> bool {
        tree.folder.is_some() && !self.stacked.iter().any(|path| path == &tree.root)
    }
}

/// Lists the project's trees and changes when git is on, or none when it is off.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` with the `VcsError`'s
/// display when the worktree list cannot be read.
///
/// Implements: rust-retry/active-worktree-retry
pub(crate) fn trees(
    root: &Path,
    config: &Config,
    repo: Option<&Path>,
) -> Result<Option<Trees>, FeatureError> {
    let Some(repo) = repo else {
        return Ok(None);
    };
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let worktrees = vcs
        .worktree_list()
        .map_err(|error| text::failed(error.to_string()))?;
    let candidates: Vec<TreeCandidate> = worktrees.iter().map(candidate).collect();
    let stacked = stacked_folders(config, repo);
    let all = change_trees(root, &candidates, &stacked);
    let entries = list_tree_changes(&all);
    Ok(Some(Trees {
        all,
        stacked,
        entries,
    }))
}

/// The folders directly under the stacked approvals root, or none when the
/// home is unset or the root cannot be read.
///
/// Implements: rust-retry/active-worktree-retry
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

/// Finds the first active change the query names.
///
/// # Errors
///
/// Returns the storage lookup's error when core refuses the query or no
/// active folder is named.
///
/// Implements: rust-retry/active-worktree-retry
/// Implements: rust-retry/retry-refusals
pub(crate) fn find_active(
    root: &Path,
    listed: Option<&Trees>,
    query: &str,
) -> Result<Located, ChangeLookupError> {
    if let Some(trees) = listed {
        return active_in(trees, query);
    }
    let entries = list_changes(root);
    let entry = find_change(&entries, query, false, &[Location::Active])?;
    Ok(Located {
        entry: entry.clone(),
        tree: ChangeTree {
            root: root.to_path_buf(),
            folder: None,
        },
    })
}

/// Finds the first active change of a listed tree set that the query names.
///
/// Implements: rust-retry/active-worktree-retry
fn active_in(trees: &Trees, query: &str) -> Result<Located, ChangeLookupError> {
    let entry = find_change(&trees.entries, query, false, &[Location::Active])?;
    let tree = trees
        .all
        .iter()
        .find(|tree| tree.folder.as_deref() == Some(entry.folder.as_str()))
        .unwrap_or(&trees.all[0]);
    Ok(Located {
        entry: entry.clone(),
        tree: tree.clone(),
    })
}

/// Finds the first archived worktree change the query names.
///
/// Implements: rust-retry/archived-retry
pub(crate) fn find_archived(trees: Option<&Trees>, query: &str) -> Option<Located> {
    let trees = trees?;
    let id = parse_change_id(query, false).ok()?;
    let entry = changes_named(&trees.entries, &id, &[Location::Archived])
        .into_iter()
        .next()?;
    let tree = trees
        .all
        .iter()
        .find(|tree| tree.folder.is_some() && entry.path.starts_with(&tree.root))?;
    Some(Located {
        entry: entry.clone(),
        tree: tree.clone(),
    })
}

/// Turns one git worktree into a tree candidate.
///
/// Implements: rust-retry/archived-retry
fn candidate(worktree: &Worktree) -> TreeCandidate {
    TreeCandidate {
        path: PathBuf::from(&worktree.path),
        branch: worktree.branch.clone(),
    }
}
