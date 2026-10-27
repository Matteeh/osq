//! Finding the active and archived change a query names.

use std::path::{Path, PathBuf};

use osq_core::{FeatureError, parse_change_id};
use osq_kernel_config::Config;
use osq_kernel_storage::{
    ChangeEntry, ChangeLookupError, ChangeTree, Location, TreeCandidate, change_trees,
    changes_named, find_change, list_changes, list_tree_changes,
};
use osq_kernel_vcs::{GitVcs, Vcs, Worktree};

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
    /// The trees, the project root's own first.
    pub(crate) trees: Vec<ChangeTree>,
    /// Every change folder, each from the tree that owns it.
    pub(crate) entries: Vec<ChangeEntry>,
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
    if repo.is_none() {
        return Ok(None);
    }
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let worktrees = vcs
        .worktree_list()
        .map_err(|error| text::failed(error.to_string()))?;
    let candidates: Vec<TreeCandidate> = worktrees.iter().map(candidate).collect();
    let trees = change_trees(root, &candidates, &[]);
    let entries = list_tree_changes(&trees);
    Ok(Some(Trees { trees, entries }))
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
        .trees
        .iter()
        .find(|tree| tree.folder.as_deref() == Some(entry.folder.as_str()))
        .unwrap_or(&trees.trees[0]);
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
        .trees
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
