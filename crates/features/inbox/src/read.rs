//! Reading a project's change folders for the inbox.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use osq_core::{FeatureError, StackCircle};
use osq_kernel_config::{Config, VcsConfig, load_config};
use osq_kernel_storage::{
    ArchivedEvents, ChangeEntry, ChangeSnapshot, ChangeTree, Location, PauseRecord, StateRecord,
    TreeCandidate, change_trees, list_changes, list_tree_changes, read_archived_events,
    read_autopilot_marker, read_change, read_plan_run, read_stack_circles, read_usage_pause,
};
use osq_kernel_vcs::{GitVcs, Vcs, Worktree, project_git_root, stacked_root};

/// The changes the inbox reads across its trees.
pub(crate) struct Changes {
    /// Every listed non-archived change, for the needs-you and running groups.
    pub(crate) all: Vec<ChangeSnapshot>,
    /// Each non-archived entry's usage pause, aligned with `all`.
    pub(crate) pauses: Vec<Option<PauseRecord>>,
    /// Each non-archived entry's autopilot planner outcome, aligned with `all`.
    pub(crate) autopilot: Vec<Option<String>>,
    /// Each non-archived entry's path, aligned with `all`.
    pub(crate) all_paths: Vec<PathBuf>,
    /// The archived changes' change stream events, in entry order.
    pub(crate) archived_events: Vec<ArchivedEvents>,
    /// The archived worktree changes and their git facts.
    pub(crate) archived: Vec<ArchivedChange>,
    /// Every listed change folder's path, for the recorded pids.
    pub(crate) paths: Vec<PathBuf>,
    /// The circles the stacked approvals wait in, or none with git off.
    pub(crate) circles: Vec<StackCircle>,
    /// The loaded config, for the stray rules.
    pub(crate) config: Config,
    /// The project root's `openspec/changes` folder, naming the root tree.
    root_changes_dir: PathBuf,
}

impl Changes {
    /// Whether `entry` belongs to the project root's tree.
    pub(crate) fn is_root(&self, entry: &ChangeEntry) -> bool {
        entry.path.starts_with(&self.root_changes_dir)
    }

    /// The root tree's archived changes' events, in listing order.
    pub(crate) fn root_archived(&self) -> impl Iterator<Item = &ArchivedEvents> {
        self.archived_events
            .iter()
            .filter(|events| self.is_root(&events.entry))
    }

    /// The archived change folder named `folder`, across every tree.
    pub(crate) fn archived_entry(&self, folder: &str) -> Option<&ChangeEntry> {
        self.archived_events
            .iter()
            .map(|events| &events.entry)
            .find(|entry| entry.folder == folder)
    }

    /// The root tree's archived change folder named `folder`.
    pub(crate) fn root_archived_entry(&self, folder: &str) -> Option<&ChangeEntry> {
        self.archived_events
            .iter()
            .map(|events| &events.entry)
            .find(|entry| self.is_root(entry) && entry.folder == folder)
    }
}

/// One archived change of a worktree tree with the facts its item needs.
pub(crate) struct ArchivedChange {
    /// The change's snapshot.
    pub(crate) snapshot: ChangeSnapshot,
    /// Whether the default branch lacks it and its branch holds an approval.
    pub(crate) not_landed: bool,
}

/// Reads the project's changes, across trees when `vcs.enabled` names git.
///
/// # Errors
///
/// Returns [`FeatureError::failed`] when the config, git or a change folder
/// cannot be read.
///
/// Implements: rust-vcs/project-root-check
pub(crate) fn changes(root: &Path) -> Result<Changes, FeatureError> {
    let config = load_config(root).map_err(|error| failed(error.to_string()))?;
    let Some(repo_root) =
        project_git_root(root, &config).map_err(|error| failed(error.to_string()))?
    else {
        return root_only(root, config);
    };
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let worktrees = vcs
        .worktree_list()
        .map_err(|error| failed(error.to_string()))?;
    let candidates: Vec<TreeCandidate> = worktrees.iter().map(candidate).collect();
    let stacked = stacked_folders(&repo_root, &config.vcs);
    let circles = read_stack_circles(&stacked);
    let trees = change_trees(root, &candidates, &stacked);
    let entries = list_tree_changes(&trees);
    let paths = entry_paths(&entries);
    let archived_events = read_archived_events(&entries);
    let read = read_entries(&entries)?;
    let archived = archived_changes(&vcs, &config, &trees, &entries, &worktrees)?;
    Ok(Changes {
        all: read.snapshots,
        pauses: read.pauses,
        autopilot: read.autopilot,
        all_paths: read.paths,
        archived_events,
        archived,
        paths,
        circles,
        config,
        root_changes_dir: changes_dir(root),
    })
}

/// Reads the project root alone, as a project without git does.
fn root_only(root: &Path, config: Config) -> Result<Changes, FeatureError> {
    let entries = list_changes(root);
    let paths = entry_paths(&entries);
    let archived_events = read_archived_events(&entries);
    let read = read_entries(&entries)?;
    Ok(Changes {
        all: read.snapshots,
        pauses: read.pauses,
        autopilot: read.autopilot,
        all_paths: read.paths,
        archived_events,
        archived: Vec::new(),
        paths,
        circles: Vec::new(),
        config,
        root_changes_dir: changes_dir(root),
    })
}

/// Each entry's change folder path, in entry order.
fn entry_paths(entries: &[ChangeEntry]) -> Vec<PathBuf> {
    entries.iter().map(|entry| entry.path.clone()).collect()
}

/// The `openspec/changes` folder under a project root.
fn changes_dir(root: &Path) -> PathBuf {
    root.join("openspec").join("changes")
}

/// The things read for a list of change entries, each aligned by entry order.
struct Entries {
    /// Each entry's snapshot.
    snapshots: Vec<ChangeSnapshot>,
    /// Each entry's usage pause.
    pauses: Vec<Option<PauseRecord>>,
    /// Each entry's autopilot planner outcome.
    autopilot: Vec<Option<String>>,
    /// Each entry's path.
    paths: Vec<PathBuf>,
}

/// Reads the non-archived change entries, usage pauses and autopilot outcomes.
fn read_entries(entries: &[ChangeEntry]) -> Result<Entries, FeatureError> {
    let mut snapshots = Vec::new();
    let mut pauses = Vec::new();
    let mut autopilot = Vec::new();
    let mut paths = Vec::new();
    for entry in entries {
        if entry.location == Location::Archived {
            continue;
        }
        let snapshot = snapshot(entry)?;
        pauses.push(read_usage_pause(&entry.path));
        autopilot.push(autopilot_outcome(entry, &snapshot));
        paths.push(entry.path.clone());
        snapshots.push(snapshot);
    }
    Ok(Entries {
        snapshots,
        pauses,
        autopilot,
        paths,
    })
}

/// The autopilot planner outcome of an active, unapproved change whose plan
/// run finished without `ready`.
///
/// Implements: rust-inbox/autopilot-planner-items
fn autopilot_outcome(entry: &ChangeEntry, snapshot: &ChangeSnapshot) -> Option<String> {
    if entry.location != Location::Active {
        return None;
    }
    if snapshot.approved {
        return None;
    }
    read_autopilot_marker(&entry.path)?;
    let record = read_plan_run(&entry.path, Path::new("/proc"))?;
    match record.outcome.as_str() {
        "running" | "ready" => None,
        outcome => Some(outcome.to_owned()),
    }
}

/// Reads one change entry in full, refusing the storage error.
pub(crate) fn snapshot(entry: &ChangeEntry) -> Result<ChangeSnapshot, FeatureError> {
    read_change(entry).map_err(|error| failed(error.to_string()))
}

/// Turns one git worktree into a tree candidate.
fn candidate(worktree: &Worktree) -> TreeCandidate {
    TreeCandidate {
        path: PathBuf::from(&worktree.path),
        branch: worktree.branch.clone(),
    }
}

/// The folders directly under the stacked approvals root, or none when the
/// home is unset or the root cannot be read.
///
/// Implements: rust-inbox/inbox-trees
fn stacked_folders(repo_root: &Path, config: &VcsConfig) -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("HOME") else {
        return Vec::new();
    };
    let stacked = stacked_root(config, repo_root, Path::new(&home));
    let Ok(entries) = std::fs::read_dir(&stacked) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect()
}

/// The archived changes of worktree trees with their git facts.
fn archived_changes(
    vcs: &GitVcs,
    config: &Config,
    trees: &[ChangeTree],
    entries: &[ChangeEntry],
    worktrees: &[Worktree],
) -> Result<Vec<ArchivedChange>, FeatureError> {
    let roots: HashSet<&Path> = worktrees
        .iter()
        .filter(|worktree| {
            worktree
                .branch
                .as_deref()
                .is_some_and(|branch| branch.starts_with("osq/"))
        })
        .map(|worktree| Path::new(&worktree.path))
        .collect();
    let fallback = config.vcs.default_branch.as_deref().unwrap_or("main");
    let default = vcs
        .default_branch(fallback)
        .map_err(|error| failed(error.to_string()))?;
    let mut archived = Vec::new();
    for entry in entries {
        if entry.location != Location::Archived || !is_worktree(trees, entry, &roots) {
            continue;
        }
        let snapshot = snapshot(entry)?;
        let folder = &entry.folder;
        let branch = format!("osq/{folder}");
        let exists = vcs
            .list_branches(&branch)
            .map_err(|error| failed(error.to_string()))?
            .iter()
            .any(|name| name == &branch);
        let path = format!("openspec/changes/archive/{folder}");
        let landed = vcs
            .path_exists(&default, &path)
            .map_err(|error| failed(error.to_string()))?;
        let approved = exists
            && vcs
                .show(&branch, &StateRecord::Approval.path_in(&path))
                .map_err(|error| failed(error.to_string()))?
                .is_some();
        archived.push(ArchivedChange {
            snapshot,
            not_landed: !landed && approved,
        });
    }
    Ok(archived)
}

/// Whether an entry belongs to a worktree tree rather than the root or a stack.
fn is_worktree(trees: &[ChangeTree], entry: &ChangeEntry, roots: &HashSet<&Path>) -> bool {
    trees.iter().any(|tree| {
        tree.folder.is_some()
            && roots.contains(tree.root.as_path())
            && entry.path.starts_with(&tree.root)
    })
}

/// Builds the failed error for an inbox read.
fn failed(message: impl Into<String>) -> FeatureError {
    FeatureError::failed("inbox", message)
}
