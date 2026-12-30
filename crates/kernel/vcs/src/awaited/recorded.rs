//! The entries one change folder at a path waits for as they are recorded.

use std::collections::BTreeSet;
use std::path::Path;

use osq_kernel_specs::read_proposal;

use super::AwaitedReads;
use super::lines::parse_overlap;
use super::types::Awaited;
use crate::VcsError;
use crate::dependency::read_stacked_on;

impl AwaitedReads {
    /// Gives what the change folder at `path` waits for as it is recorded:
    /// each awaited `depends_on` entry, then each awaited overlap line.
    ///
    /// # Errors
    ///
    /// Returns a [`VcsError`] as it is when a git read fails.
    ///
    /// Implements: rust-vcs/awaited-changes
    pub fn recorded(&self, path: &Path) -> Result<Vec<Awaited>, VcsError> {
        let mut awaited = Vec::new();
        let mut named = BTreeSet::new();
        self.record_declared(path, &mut named, &mut awaited)?;
        self.record_overlaps(path, &mut named, &mut awaited)?;
        Ok(awaited)
    }

    /// Appends each awaited `depends_on` entry of `path` not named yet.
    fn record_declared(
        &self,
        path: &Path,
        named: &mut BTreeSet<String>,
        awaited: &mut Vec<Awaited>,
    ) -> Result<(), VcsError> {
        for id in depends_on(path) {
            let Some(folder) = self.named_folder(&id) else {
                continue;
            };
            if named.contains(&folder) {
                continue;
            }
            let Some(hash) = self.awaited_hash(&folder)? else {
                continue;
            };
            named.insert(folder.clone());
            awaited.push(Awaited {
                folder,
                hash,
                overlap: None,
                reapproved: false,
            });
        }
        Ok(())
    }

    /// Appends each awaited overlap line of `path` not named yet.
    fn record_overlaps(
        &self,
        path: &Path,
        named: &mut BTreeSet<String>,
        awaited: &mut Vec<Awaited>,
    ) -> Result<(), VcsError> {
        for raw in stacked_on_text(path).lines() {
            let Some(line) = parse_overlap(raw) else {
                continue;
            };
            if named.contains(line.folder) {
                continue;
            }
            let Some(hash) = self.awaited_hash(line.folder)? else {
                continue;
            };
            named.insert(line.folder.to_owned());
            awaited.push(Awaited {
                folder: line.folder.to_owned(),
                hash: line.hash.to_owned(),
                reapproved: line.hash != hash,
                overlap: Some(line.capabilities),
            });
        }
        Ok(())
    }
}

/// The `depends_on` ids a change folder's proposal declares, or none when it
/// cannot be read.
pub(super) fn depends_on(path: &Path) -> Vec<String> {
    read_proposal(&path.join("proposal.md"))
        .map(|proposal| proposal.depends_on)
        .unwrap_or_default()
}

/// The `.run/stacked-on` text of `path`, or empty when it cannot be read.
pub(super) fn stacked_on_text(path: &Path) -> String {
    read_stacked_on(path).unwrap_or_default()
}
