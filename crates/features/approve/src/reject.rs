//! Running `reject`: read arguments, read the config, find the change, reject it.

mod args;
mod eligibility;
mod markers;
mod record;
pub(crate) mod stacked;
mod text;
pub(crate) mod time;
mod worktree;

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::FeatureError;
use osq_kernel_config::{Config, load_config};
use osq_kernel_storage::{
    ChangeEntry, ChangeTree, Location, TreeCandidate, change_trees, find_change, list_changes,
    list_tree_changes, read_stack_circles,
};
use osq_kernel_vcs::{GitVcs, Vcs, Worktree, project_git_root};

/// The command every rejection failure names.
const REJECT: &str = "reject";

/// The active change a rejection query names, and the tree it lives in.
struct Found {
    /// The active change folder.
    entry: ChangeEntry,
    /// The root of the tree that holds the change.
    tree_root: PathBuf,
    /// Whether the change sits in an osq worktree.
    worktree: bool,
    /// Whether the change sits in a stacked approval.
    stacked: bool,
    /// The folders directly under the stacked approvals root.
    stacked_folders: Vec<PathBuf>,
}

/// The project root's trees and the stacked folders they were built from.
struct Trees {
    /// Every tree, the root first, then its worktrees and stacked approvals.
    all: Vec<ChangeTree>,
    /// The folders directly under the stacked approvals root.
    stacked: Vec<PathBuf>,
}

/// Runs `reject` for one change id and reason, returning its lines.
///
/// # Errors
///
/// Returns a `Usage` error before reading any file when the arguments do not
/// hold one id and one non-empty reason, a `Failed` error with the command
/// `reject` when `osq.toml` does not load or the root sits below its
/// repository's top level, and every refusal, git failure and filesystem
/// failure the reject requirements name.
///
/// Implements: rust-approve/reject-arguments
/// Implements: rust-approve/reject-refusals
/// Implements: rust-approve/reject-eligibility
/// Implements: rust-approve/rejection-record
/// Implements: rust-approve/worktree-rejection
/// Implements: rust-approve/stacked-rejection
pub(crate) fn run_reject(root: &Path, arguments: &[String]) -> Result<String, FeatureError> {
    let parsed = args::parse(arguments)?;
    let config = load_config(root).map_err(|error| failed(error.to_string()))?;
    let repo = project_git_root(root, &config).map_err(|error| failed(error.to_string()))?;
    let found = locate(root, &config, repo.as_deref(), &parsed.id)?;
    let entry = &found.entry;
    let destination = found
        .tree_root
        .join("openspec")
        .join("changes")
        .join("rejected")
        .join(&entry.folder);
    if !found.stacked {
        refuse_destination(&found.tree_root, &destination, &entry.folder)?;
    }
    let markers = markers::read(&entry.path);
    let in_circle = found.stacked && folder_in_circle(&entry.folder, &found.stacked_folders);
    refuse_running(&entry.folder, &markers)?;
    refuse_healthy(&entry.folder, &markers, in_circle)?;
    if found.stacked {
        stacked::withdraw(root, &found.tree_root, &entry.folder)
            .map_err(|error| failed(error.to_string()))?;
        return Ok(text::stacked_rejected(
            &entry.folder,
            &parsed.reason,
            &found.tree_root,
        ));
    }
    let timestamp = time::now();
    move_change(&entry.path, &destination)?;
    record::write(&destination, &parsed.reason, &timestamp)
        .map_err(|error| failed(error.to_string()))?;
    if found.worktree {
        let outcome = worktree::finish(
            &found.tree_root,
            &config,
            text::id(&entry.folder),
            &entry.path,
            &destination,
            &parsed.reason,
        );
        return Ok(text::worktree_rejected(
            &entry.folder,
            &parsed.reason,
            &outcome,
        ));
    }
    Ok(text::rejected(&entry.folder, &parsed.reason, &destination))
}

/// Finds the change in the root's worktrees when git is on, else in the root.
///
/// # Errors
///
/// Returns a `Failed` error with the command `reject` when git cannot list the
/// worktrees, or when no active change matches the query.
///
/// Implements: rust-approve/worktree-rejection
fn locate(
    root: &Path,
    config: &Config,
    repo: Option<&Path>,
    query: &str,
) -> Result<Found, FeatureError> {
    if repo.is_some() {
        return locate_trees(root, config, query);
    }
    let changes = list_changes(root);
    let entry = find_change(&changes, query, false, &[Location::Active])
        .map_err(|error| failed(error.to_string()))?;
    Ok(Found {
        entry: entry.clone(),
        tree_root: root.to_path_buf(),
        worktree: false,
        stacked: false,
        stacked_folders: Vec::new(),
    })
}

/// Finds the first active change the query names across the root's trees.
///
/// Implements: rust-approve/worktree-rejection
fn locate_trees(root: &Path, config: &Config, query: &str) -> Result<Found, FeatureError> {
    let trees = trees(root, config)?;
    let listing = list_tree_changes(&trees.all);
    let entry = find_change(&listing, query, false, &[Location::Active])
        .map_err(|error| failed(error.to_string()))?;
    let tree = trees
        .all
        .iter()
        .find(|tree| entry.path.starts_with(&tree.root))
        .ok_or_else(|| failed(format!("no tree holds {}", entry.folder)))?;
    let stacked = trees.stacked.iter().any(|path| path == &tree.root);
    let worktree = !stacked && tree.folder.is_some();
    Ok(Found {
        worktree,
        stacked,
        tree_root: tree.root.clone(),
        entry: entry.clone(),
        stacked_folders: trees.stacked,
    })
}

/// The project root's trees, with its worktrees and its stacked approvals.
///
/// Implements: rust-approve/worktree-rejection
/// Implements: rust-approve/stacked-rejection
fn trees(root: &Path, config: &Config) -> Result<Trees, FeatureError> {
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let worktrees = vcs
        .worktree_list()
        .map_err(|error| failed(error.to_string()))?;
    let candidates: Vec<TreeCandidate> = worktrees.into_iter().map(candidate).collect();
    let stacked = stacked::folders(root, config, &vcs, "reject")?;
    Ok(Trees {
        all: change_trees(root, &candidates, &stacked),
        stacked,
    })
}

/// Turns one git worktree into a tree candidate.
///
/// Implements: rust-approve/worktree-rejection
fn candidate(worktree: Worktree) -> TreeCandidate {
    TreeCandidate {
        path: PathBuf::from(worktree.path),
        branch: worktree.branch,
    }
}

/// Refuses when the rejected destination already exists, writing nothing.
///
/// Implements: rust-approve/reject-refusals
fn refuse_destination(root: &Path, destination: &Path, folder: &str) -> Result<(), FeatureError> {
    if destination.exists() {
        Err(failed(text::destination_exists(root, destination, folder)))
    } else {
        Ok(())
    }
}

/// Refuses a change that has any running task.
///
/// Implements: rust-approve/reject-refusals
fn refuse_running(folder: &str, markers: &markers::Markers) -> Result<(), FeatureError> {
    if eligibility::running(markers) {
        Err(failed(text::running(folder)))
    } else {
        Ok(())
    }
}

/// Refuses an approved change that has not failed and is not in a circle.
///
/// Implements: rust-approve/reject-refusals
/// Implements: rust-approve/stacked-rejection
fn refuse_healthy(
    folder: &str,
    markers: &markers::Markers,
    in_circle: bool,
) -> Result<(), FeatureError> {
    if eligibility::approved(markers) && !eligibility::failed(markers) && !in_circle {
        Err(failed(text::healthy(folder)))
    } else {
        Ok(())
    }
}

/// Whether `folder` is one of the folders of a circle among `stacked`.
///
/// Implements: rust-approve/stacked-rejection
fn folder_in_circle(folder: &str, stacked: &[PathBuf]) -> bool {
    read_stack_circles(stacked)
        .iter()
        .any(|circle| circle.folders.iter().any(|name| name == folder))
}

/// Creates `openspec/changes/rejected/` and renames the change folder into it.
///
/// Implements: rust-approve/rejection-record
fn move_change(source: &Path, destination: &Path) -> Result<(), FeatureError> {
    let rejected = destination
        .parent()
        .expect("a rejection destination sits inside a parent folder");
    fs::create_dir_all(rejected)
        .map_err(|error| failed(error.to_string()))
        .and_then(|()| fs::rename(source, destination).map_err(|error| failed(error.to_string())))
}

/// Builds a failed rejection error with `message`.
fn failed(message: String) -> FeatureError {
    FeatureError::failed(REJECT, message)
}
