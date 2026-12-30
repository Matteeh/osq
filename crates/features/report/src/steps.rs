//! The `steps` operation: when the newest finished changes reached each step.
//!
//! Implements: rust-report/steps-operation

use std::collections::HashMap;
use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_config::{Config, load_config};
use osq_kernel_storage::{
    ArchivedEvents, StepTimes, read_archived_events, read_step_times, timestamp_ms, timestamp_text,
};
use osq_kernel_vcs::{GitVcs, Vcs, VcsError, project_git_root};
use serde_json::{Value, json};

use crate::report::{entries, failed};

/// How many of the newest finished changes are read, so a long history stays quick.
const NEWEST: usize = 60;

/// Builds the `steps` document of one root, newest archived change first.
///
/// # Errors
///
/// Returns a failed error for a refused `osq.toml`, a failing worktree listing
/// or a git program that cannot start.
///
/// Implements: rust-report/steps-operation
pub(crate) fn document(root: &Path) -> Result<Value, FeatureError> {
    let config = load_config(root).map_err(|error| failed(error.to_string()))?;
    let repo_root = project_git_root(root, &config).map_err(|error| failed(error.to_string()))?;
    let landed = match &repo_root {
        Some(_) => land_times(root, &config).map_err(|error| failed(error.to_string()))?,
        None => HashMap::new(),
    };
    let entries = entries::entries(root, &config, repo_root)?;
    let changes: Vec<Value> = newest(read_archived_events(&entries))
        .iter()
        .map(|archived| {
            let folder = &archived.entry.folder;
            let times = read_step_times(&archived.entry.path);
            change(folder, &times, landed.get(folder.as_str()))
        })
        .collect();
    Ok(json!({ "changes": changes }))
}

/// The newest archived changes with a readable archive time, newest first.
fn newest(archived: Vec<ArchivedEvents>) -> Vec<ArchivedEvents> {
    let mut timed: Vec<(i64, ArchivedEvents)> = archived
        .into_iter()
        .filter_map(|change| Some((timestamp_ms(change.archived_at.as_deref()?)?, change)))
        .collect();
    timed.sort_by(|(left, first), (right, second)| {
        (right, &second.entry.folder).cmp(&(left, &first.entry.folder))
    });
    timed
        .into_iter()
        .take(NEWEST)
        .map(|(_, change)| change)
        .collect()
}

/// When each change landed on the default branch, by its folder.
fn land_times(root: &Path, config: &Config) -> Result<HashMap<String, String>, VcsError> {
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let branch = vcs.default_branch(config.vcs.default_branch.as_deref().unwrap_or("main"))?;
    Ok(vcs
        .trailer_times(&branch, "Osq-Change")?
        .into_iter()
        .map(|(folder, seconds)| (folder, timestamp_text(seconds * 1000)))
        .collect())
}

/// One change as the document writes it, with null for a time nobody recorded.
fn change(folder: &str, times: &StepTimes, landed: Option<&String>) -> Value {
    let stops: Vec<Value> = times
        .stops
        .iter()
        .map(|stop| json!({ "task": stop.task, "reason": stop.reason, "at": stop.at }))
        .collect();
    json!({
        "change": folder,
        "planned": times.planned,
        "approved": times.approved,
        "started": times.started,
        "built": times.built,
        "finished": times.archived,
        "landed": landed,
        "stops": stops,
    })
}
