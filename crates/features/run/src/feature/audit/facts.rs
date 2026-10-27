//! The manual and sync facts the writer labelling reads from the tree.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{Event, parse_event_line};
use osq_kernel_config::Config;
use osq_kernel_storage::{ChangeEntry, read_manual_edits};
use osq_kernel_vcs::{GitVcs, Vcs};

/// The default branch a project that names none syncs from.
const DEFAULT_BRANCH: &str = "main";

/// Every path one manual edit record of the tree's root lists.
pub(crate) fn manual_paths(root: &Path) -> BTreeSet<String> {
    read_manual_edits(root)
        .into_iter()
        .flat_map(|record| record.paths)
        .collect()
}

/// The differing paths whose tree bytes equal the default branch's version.
pub(crate) fn sync_paths(
    root: &Path,
    entry: &ChangeEntry,
    config: &Config,
    commits: bool,
    paths: &[String],
) -> Result<BTreeSet<String>, FeatureError> {
    if !commits {
        return Ok(BTreeSet::new());
    }
    if paths.is_empty() {
        return Ok(BTreeSet::new());
    }
    if !has_synced(entry) {
        return Ok(BTreeSet::new());
    }
    let fallback = config
        .vcs
        .default_branch
        .as_deref()
        .unwrap_or(DEFAULT_BRANCH);
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let branch = vcs
        .default_branch(fallback)
        .map_err(|error| failed(error.to_string()))?;
    let mut equal = BTreeSet::new();
    for path in paths {
        let tree = fs::read(root.join(path)).ok();
        let branch = vcs
            .show(&branch, path)
            .map_err(|error| failed(error.to_string()))?
            .map(String::into_bytes);
        if tree == branch {
            equal.insert(path.clone());
        }
    }
    Ok(equal)
}

/// Whether the change's stream holds a `synced` event.
fn has_synced(entry: &ChangeEntry) -> bool {
    let path = entry.path.join(".run").join("events").join("change.jsonl");
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    text.lines().any(|line| {
        parse_event_line(line.trim())
            .is_ok_and(|envelope| matches!(envelope.event, Event::Synced(_)))
    })
}

/// Builds the failed error for a git read the sync facts need.
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
