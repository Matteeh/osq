//! Recent changes of capability pages: archived changes that touched them.
//!
//! Implements: rust-docs/recent-changes

use std::cmp::Ordering;
use std::fs;
use std::path::Path;

use osq_kernel_specs::{parse_frontmatter, section};
use osq_kernel_storage::{Location, list_changes, read_change_times};
use serde::Serialize;

use super::text;

/// How many archived changes a capability page lists.
const LIMIT: usize = 5;
/// The change folder's proposal document.
const PROPOSAL: &str = "proposal.md";

/// One recent change as a capability page shows it.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RecentChange {
    /// The folder's leading digits.
    id: String,
    /// The archived change folder's name.
    folder: String,
    /// The day of its archive time, or null.
    archived_on: Option<String>,
    /// The first sentence of its proposal's Goal, or empty text.
    goal: String,
}

/// One archived change with the capabilities its delta names.
pub(super) struct ArchivedChange {
    /// The recent-change entry of the archived change.
    page: RecentChange,
    /// The capabilities whose delta spec the change holds.
    capabilities: Vec<String>,
}

/// Reads every archived change of `root`.
///
/// Implements: rust-docs/recent-changes
pub(super) fn archived(root: &Path) -> Vec<ArchivedChange> {
    list_changes(root)
        .into_iter()
        .filter(|entry| entry.location == Location::Archived)
        .map(|entry| ArchivedChange {
            page: RecentChange {
                id: leading_digits(&entry.folder),
                folder: entry.folder.clone(),
                archived_on: day_of(read_change_times(&entry.path).archived),
                goal: goal(&entry.path),
            },
            capabilities: delta_capabilities(&entry.path),
        })
        .collect()
}

/// The last five archived changes with a delta for `capability`.
///
/// Implements: rust-docs/recent-changes
pub(super) fn for_capability(archived: &[ArchivedChange], capability: &str) -> Vec<RecentChange> {
    let mut matching: Vec<&ArchivedChange> = archived
        .iter()
        .filter(|change| change.capabilities.iter().any(|name| name == capability))
        .collect();
    matching.sort_by(|left, right| compare(left, right));
    matching
        .into_iter()
        .take(LIMIT)
        .map(|change| change.page.clone())
        .collect()
}

/// Orders archived changes by highest number first, then folder name.
fn compare(left: &ArchivedChange, right: &ArchivedChange) -> Ordering {
    let left_number = left.page.id.parse::<i128>().ok();
    let right_number = right.page.id.parse::<i128>().ok();
    right_number
        .cmp(&left_number)
        .then_with(|| left.page.folder.cmp(&right.page.folder))
}

/// A folder name's leading digits, as written.
fn leading_digits(folder: &str) -> String {
    folder.chars().take_while(char::is_ascii_digit).collect()
}

/// The UTC day of an archive timestamp as `YYYY-MM-DD`, or null.
fn day_of(archived: Option<String>) -> Option<String> {
    archived.and_then(|timestamp| timestamp.get(..10).map(str::to_owned))
}

/// The first sentence of the proposal's Goal, or empty text.
fn goal(folder: &Path) -> String {
    let Ok(text) = fs::read_to_string(folder.join(PROPOSAL)) else {
        return String::new();
    };
    let Ok(frontmatter) = parse_frontmatter(&text) else {
        return String::new();
    };
    text::first_sentence(&section(&frontmatter.body, "Goal"))
}

/// The capability names whose delta spec the change holds.
fn delta_capabilities(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder.join("specs")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter(|entry| entry.path().join("spec.md").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}
