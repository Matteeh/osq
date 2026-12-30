//! Working out what a change waits for from git and the change folders.

mod approval;
mod capabilities;
mod lines;
mod recorded;
mod types;

pub use types::Awaited;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use osq_core::{DependencyState, parse_change_id};
use osq_kernel_config::VcsConfig;
use osq_kernel_storage::{ChangeEntry, Location, changes_named};

use crate::dependency::default_branch;
use crate::{GitVcs, Vcs, VcsError, read_dependency_state};

/// The locations a `depends_on` entry may name.
const NAMED_LOCATIONS: [Location; 3] = [Location::Active, Location::Archived, Location::Rejected];

/// The reads one repository shares while working out what changes wait for.
#[derive(Debug)]
pub struct AwaitedReads {
    /// The repository's git reads.
    vcs: GitVcs,
    /// The version control settings.
    config: VcsConfig,
    /// The repository root.
    repo: PathBuf,
    /// The home folder.
    home: PathBuf,
    /// The change folders of every tree, in listing order.
    entries: Vec<ChangeEntry>,
    /// Each folder's first path in `entries`.
    paths: BTreeMap<String, PathBuf>,
    /// The folders the default branch has archived.
    landed: BTreeSet<String>,
}

impl AwaitedReads {
    /// Holds the reads of one repository: its git reads, settings, root, home
    /// folder and the change folders of every tree.
    ///
    /// # Errors
    ///
    /// Returns a [`VcsError`] as it is when the default branch or its archive
    /// listing cannot be read.
    ///
    /// Implements: rust-vcs/awaited-changes
    pub fn new(
        vcs: &GitVcs,
        config: &VcsConfig,
        repo: &Path,
        home: &Path,
        entries: &[ChangeEntry],
    ) -> Result<Self, VcsError> {
        let default = default_branch(vcs, config)?;
        let landed = vcs
            .list_folder(&default, "openspec/changes/archive")?
            .into_iter()
            .collect();
        Ok(Self {
            vcs: vcs.clone(),
            config: config.clone(),
            repo: repo.to_path_buf(),
            home: home.to_path_buf(),
            entries: entries.to_vec(),
            paths: first_paths(entries),
            landed,
        })
    }

    /// The approved or archived hash the change `folder` reads, or none when
    /// it is not awaited.
    ///
    /// # Errors
    ///
    /// Returns a [`VcsError`] as it is when a git read fails.
    fn awaited_hash(&self, folder: &str) -> Result<Option<String>, VcsError> {
        if self.landed.contains(folder) {
            return Ok(None);
        }
        let state = read_dependency_state(&self.vcs, &self.config, &self.repo, &self.home, folder)?;
        Ok(match state {
            DependencyState::Approved(hash) | DependencyState::Archived(hash) => Some(hash),
            DependencyState::Landed | DependencyState::Unapproved => None,
        })
    }

    /// The first change folder the `depends_on` entry `id` names.
    fn named_folder(&self, id: &str) -> Option<String> {
        let id = parse_change_id(id, false).ok()?;
        changes_named(&self.entries, &id, &NAMED_LOCATIONS)
            .into_iter()
            .next()
            .map(|entry| entry.folder.clone())
    }
}

/// Each folder's first path in the listed changes.
fn first_paths(entries: &[ChangeEntry]) -> BTreeMap<String, PathBuf> {
    let mut paths = BTreeMap::new();
    for entry in entries {
        paths
            .entry(entry.folder.clone())
            .or_insert_with(|| entry.path.clone());
    }
    paths
}
