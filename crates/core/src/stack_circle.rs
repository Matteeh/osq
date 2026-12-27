//! The pure rule finding stacked approvals that wait for each other.
//!
//! Core takes each stacked folder's `.run/stacked-on` lines and gives the
//! circles their waits form, with the folder to reject and the command that
//! breaks each circle. It does no IO: storage reads the files.
//!
//! Implements: rust-core/stack-circle-rule

use std::collections::{BTreeMap, BTreeSet};

use crate::stack_cut::StackedOnLine;

/// One circle of stacked approvals waiting for each other.
///
/// Implements: rust-core/stack-circle-rule
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackCircle {
    /// The circle's folders, sorted.
    pub folders: Vec<String>,
    /// The folder to reject to break the circle.
    pub reject: String,
    /// The folders to wait for to start after the rejection, sorted.
    pub starts: Vec<String>,
}

impl StackCircle {
    /// The command that rejects the circle's folder.
    ///
    /// Implements: rust-core/stack-circle-rule
    #[must_use]
    pub fn command(&self) -> String {
        format!(
            "osq reject {} --reason \"waits in a circle\"",
            folder_id(&self.reject)
        )
    }

    /// The detail text explaining the circle and how to leave it.
    ///
    /// Implements: rust-core/stack-circle-rule
    #[must_use]
    pub fn detail(&self) -> String {
        let ids = self
            .folders
            .iter()
            .map(|folder| folder_id(folder))
            .collect::<Vec<_>>()
            .join(", ");
        let reject_id = folder_id(&self.reject);
        if self.starts.is_empty() {
            format!(
                "{ids} wait for each other; after this command, change what {reject_id} waits for, then approve it again"
            )
        } else {
            let starts = self
                .starts
                .iter()
                .map(|folder| folder_id(folder))
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "{ids} wait for each other; after this command, wait for {starts} to start, then approve {reject_id} again"
            )
        }
    }
}

/// The change id a folder leads with: its leading ASCII digits, or its whole name.
fn folder_id(folder: &str) -> &str {
    let digits = folder.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        folder
    } else {
        &folder[..digits]
    }
}

/// Finds the circles among the stacked folders and their `.run/stacked-on` lines.
///
/// Each key is a stacked folder, with its lines as "Stack cut rule" parses
/// them. The circles are sorted by their first folder.
///
/// Implements: rust-core/stack-circle-rule
#[must_use]
pub fn stack_circles(lines: BTreeMap<String, Vec<StackedOnLine>>) -> Vec<StackCircle> {
    let entries: Vec<(String, Vec<StackedOnLine>)> = lines.into_iter().collect();
    let position: BTreeMap<&str, usize> = entries
        .iter()
        .enumerate()
        .map(|(index, (folder, _))| (folder.as_str(), index))
        .collect();
    let adjacency = build_adjacency(&entries, &position);
    let reach: Vec<BTreeSet<usize>> = (0..entries.len())
        .map(|index| reachable(index, &adjacency))
        .collect();
    let declared = declared_names(&entries);
    let mut remaining: BTreeSet<usize> = (0..entries.len())
        .filter(|&index| reach[index].contains(&index))
        .collect();
    let mut circles = Vec::new();
    while let Some(first) = remaining.iter().next().copied() {
        let group: Vec<usize> = remaining
            .iter()
            .copied()
            .filter(|&other| reach[first].contains(&other) && reach[other].contains(&first))
            .collect();
        for index in &group {
            remaining.remove(index);
        }
        circles.push(build_circle(&entries, &declared, &group));
    }
    circles
}

/// Builds each folder's set of stacked folders its lines name.
fn build_adjacency(
    entries: &[(String, Vec<StackedOnLine>)],
    position: &BTreeMap<&str, usize>,
) -> Vec<BTreeSet<usize>> {
    entries
        .iter()
        .map(|(_, lines)| {
            lines
                .iter()
                .filter_map(|line| position.get(line.folder.as_str()).copied())
                .collect()
        })
        .collect()
}

/// The folders reachable from `start` by one or more lines.
fn reachable(start: usize, adjacency: &[BTreeSet<usize>]) -> BTreeSet<usize> {
    let mut seen = BTreeSet::new();
    let mut stack: Vec<usize> = adjacency[start].iter().copied().collect();
    while let Some(node) = stack.pop() {
        if seen.insert(node) {
            stack.extend(adjacency[node].iter().copied());
        }
    }
    seen
}

/// Every folder a declared line of any stacked folder names.
fn declared_names(entries: &[(String, Vec<StackedOnLine>)]) -> BTreeSet<String> {
    entries
        .iter()
        .flat_map(|(_, lines)| lines.iter())
        .filter(|line| line.overlap.is_none())
        .map(|line| line.folder.clone())
        .collect()
}

/// Builds one circle from its sorted group of folder indexes.
fn build_circle(
    entries: &[(String, Vec<StackedOnLine>)],
    declared: &BTreeSet<String>,
    group: &[usize],
) -> StackCircle {
    let folders: Vec<String> = group
        .iter()
        .map(|&index| entries[index].0.clone())
        .collect();
    let reject = folders
        .iter()
        .find(|folder| !declared.contains(folder.as_str()))
        .cloned()
        .unwrap_or_else(|| folders[0].clone());
    let starts = if declared.contains(&reject) {
        Vec::new()
    } else {
        group
            .iter()
            .filter(|&&index| entries[index].1.iter().any(|line| line.folder == reject))
            .map(|&index| entries[index].0.clone())
            .collect()
    };
    StackCircle {
        folders,
        reject,
        starts,
    }
}
