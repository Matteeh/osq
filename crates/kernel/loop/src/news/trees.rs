//! The trees change news watches: the checkout, its worktrees, the stacked
//! approvals and the tree record.
//!
//! Implements: rust-loop/change-news

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_config::Config;
use osq_kernel_storage::{TreeCandidate, change_trees, state_wake_folder};
use osq_kernel_vcs::{GitVcs, Vcs, Worktree, project_git_root, stacked_root};

/// The folders to watch for change news.
pub(crate) struct WatchSet {
    /// `<root>/openspec`, watched recursively.
    pub(crate) openspec: PathBuf,
    /// The change folders of the other trees, watched recursively.
    pub(crate) folders: Vec<PathBuf>,
    /// The tree record file, whose folder alone is watched.
    pub(crate) tree_record: Option<PathBuf>,
    /// The folder a database touches a change's file in, watched alone.
    pub(crate) state: Option<PathBuf>,
}

impl WatchSet {
    /// The watches of a checkout alone.
    pub(crate) fn checkout(root: &Path) -> Self {
        Self {
            openspec: root.join("openspec"),
            folders: Vec::new(),
            tree_record: None,
            state: state_wake_folder(root),
        }
    }

    /// Every recursively watched folder, `<root>/openspec` first.
    pub(crate) fn watched(&self) -> Vec<PathBuf> {
        let mut watched = Vec::with_capacity(self.folders.len() + 1);
        watched.push(self.openspec.clone());
        watched.extend(self.folders.iter().cloned());
        watched
    }

    /// The folder holding the tree record, when one is watched.
    pub(crate) fn record_folder(&self) -> Option<&Path> {
        self.tree_record.as_deref().and_then(Path::parent)
    }

    /// Whether the folders to watch differ from another set.
    pub(crate) fn differs_from(&self, other: &Self) -> bool {
        (&self.folders, &self.tree_record, &self.state)
            != (&other.folders, &other.tree_record, &other.state)
    }

    /// Whether an event named one of the watched folders itself.
    pub(crate) fn named(&self, paths: &[PathBuf]) -> bool {
        paths.iter().any(|path| {
            path == &self.openspec
                || self.folders.contains(path)
                || self.record_folder() == Some(path.as_path())
        })
    }
}

/// Looks the trees up, or fails when git cannot answer.
pub(crate) fn discover(root: &Path, home: &Path, config: &Config) -> Result<WatchSet, ()> {
    let mut watches = WatchSet::checkout(root);
    let repo = match project_git_root(root, config) {
        Ok(None) => return Ok(watches),
        Ok(Some(repo)) => repo,
        Err(_) => return Err(()),
    };
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let worktrees = vcs.worktree_list().map_err(|_| ())?;
    let tree_record = vcs.tree_record_path().map_err(|_| ())?;
    let candidates: Vec<TreeCandidate> = worktrees.iter().map(candidate).collect();
    let stacked = stacked_folders(config, &repo, home);
    for tree in change_trees(root, &candidates, &stacked)
        .into_iter()
        .skip(1)
    {
        if let Some(folder) = tree.folder
            && let Some(path) = change_folder(&tree.root, &folder)
        {
            watches.folders.push(path);
        }
    }
    watches.tree_record = tree_record;
    Ok(watches)
}

/// Turns one git worktree into a tree candidate.
fn candidate(worktree: &Worktree) -> TreeCandidate {
    TreeCandidate {
        path: PathBuf::from(&worktree.path),
        branch: worktree.branch.clone(),
    }
}

/// The folders directly under the stacked approvals root, sorted.
fn stacked_folders(config: &Config, repo: &Path, home: &Path) -> Vec<PathBuf> {
    let root = stacked_root(&config.vcs, repo, home);
    let Ok(entries) = fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect();
    folders.sort();
    folders
}

/// The first existing change folder of a tree, or none.
fn change_folder(root: &Path, folder: &str) -> Option<PathBuf> {
    let changes = root.join("openspec").join("changes");
    let candidates = [
        changes.join(folder),
        changes.join("archive").join(folder),
        changes.join("rejected").join(folder),
    ];
    candidates.into_iter().find(|path| path.exists())
}
