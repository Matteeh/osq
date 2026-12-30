//! Working out what a change at a path would wait for if approved now.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::AwaitedReads;
use super::capabilities;
use super::lines::parse_overlap;
use super::recorded::{depends_on, stacked_on_text};
use super::types::Awaited;
use crate::VcsError;

impl AwaitedReads {
    /// Gives what the change `folder` at `path` would wait for if it were
    /// approved now.
    ///
    /// # Errors
    ///
    /// Returns a [`VcsError`] as it is when a git read fails.
    ///
    /// Implements: rust-vcs/awaited-for-approval
    pub fn for_approval(&self, path: &Path, folder: &str) -> Result<Vec<Awaited>, VcsError> {
        let mut declared = Vec::new();
        for entry in self.recorded(path)? {
            if entry.overlap.is_some() && self.waits_for(&entry.folder, folder)? {
                continue;
            }
            declared.push(entry);
        }
        let mut overlaps = Vec::new();
        for overlap in self.overlaps(path, folder)? {
            if !self.waits_for(&overlap.folder, folder)? {
                overlaps.push(overlap);
            }
        }
        if overlaps.is_empty() {
            return Ok(declared);
        }
        self.without_awaited_by_other(declared, overlaps)
    }

    /// Each other awaited folder sharing a delta capability, sorted by folder.
    fn overlaps(&self, path: &Path, folder: &str) -> Result<Vec<Awaited>, VcsError> {
        let own = capabilities::read(path);
        if own.is_empty() {
            return Ok(Vec::new());
        }
        let mut seen = BTreeSet::from([folder.to_owned()]);
        let mut overlaps = Vec::new();
        for entry in &self.entries {
            if !seen.insert(entry.folder.clone()) {
                continue;
            }
            let shared: Vec<String> = capabilities::read(&entry.path)
                .intersection(&own)
                .cloned()
                .collect();
            if shared.is_empty() {
                continue;
            }
            let Some(hash) = self.awaited_hash(&entry.folder)? else {
                continue;
            };
            overlaps.push(Awaited {
                folder: entry.folder.clone(),
                hash,
                overlap: Some(shared),
                reapproved: false,
            });
        }
        overlaps.sort_by(|left, right| left.folder.cmp(&right.folder));
        Ok(overlaps)
    }

    /// Leaves each overlap no earlier entry names and no other endpoint's
    /// closure holds.
    fn without_awaited_by_other(
        &self,
        declared: Vec<Awaited>,
        overlaps: Vec<Awaited>,
    ) -> Result<Vec<Awaited>, VcsError> {
        let endpoints = endpoints(&declared, &overlaps);
        let closures = self.closures(&endpoints)?;
        let mut named: BTreeSet<String> =
            declared.iter().map(|entry| entry.folder.clone()).collect();
        let mut result = declared;
        for overlap in overlaps {
            if named.contains(&overlap.folder) {
                continue;
            }
            let awaited_by_other = endpoints.iter().any(|other| {
                other != &overlap.folder
                    && closures
                        .get(other)
                        .is_some_and(|closure| closure.contains(&overlap.folder))
            });
            if awaited_by_other {
                continue;
            }
            named.insert(overlap.folder.clone());
            result.push(overlap);
        }
        Ok(result)
    }

    /// Whether `folder` already waits for `change`, through an entry at its
    /// own path or at the path of a folder in its closure.
    fn waits_for(&self, folder: &str, change: &str) -> Result<bool, VcsError> {
        let Some(path) = self.paths.get(folder) else {
            return Ok(false);
        };
        if self.names_change(path, change) {
            return Ok(true);
        }
        for reached in self.closure(folder)? {
            if let Some(path) = self.paths.get(&reached)
                && self.names_change(path, change)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether an entry at `path` names `change`, whatever `change`'s state.
    fn names_change(&self, path: &Path, change: &str) -> bool {
        for id in depends_on(path) {
            if self.named_folder(&id).as_deref() == Some(change) {
                return true;
            }
        }
        stacked_on_text(path)
            .lines()
            .any(|raw| parse_overlap(raw).is_some_and(|line| line.folder == change))
    }

    /// Every folder reached by following recorded entries from `start`,
    /// leaving out `start` itself.
    fn closure(&self, start: &str) -> Result<BTreeSet<String>, VcsError> {
        let mut reached = BTreeSet::new();
        let mut seen: BTreeSet<String> = BTreeSet::from([start.to_owned()]);
        let mut stack = vec![start.to_owned()];
        while let Some(current) = stack.pop() {
            let Some(path) = self.paths.get(&current) else {
                continue;
            };
            for entry in self.recorded(path)? {
                reached.insert(entry.folder.clone());
                if seen.insert(entry.folder.clone()) {
                    stack.push(entry.folder);
                }
            }
        }
        reached.remove(start);
        Ok(reached)
    }

    /// Each endpoint's closure, computed once.
    fn closures(
        &self,
        endpoints: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, BTreeSet<String>>, VcsError> {
        let mut closures = BTreeMap::new();
        for endpoint in endpoints {
            closures.insert(endpoint.clone(), self.closure(endpoint)?);
        }
        Ok(closures)
    }
}

/// Every endpoint folder, once, from the recorded entries and the overlaps.
fn endpoints(declared: &[Awaited], overlaps: &[Awaited]) -> BTreeSet<String> {
    declared
        .iter()
        .chain(overlaps)
        .map(|entry| entry.folder.clone())
        .collect()
}
