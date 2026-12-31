//! Reacting to a `conflict_found` event the loop found.

mod reopen;
mod stop;
mod sync;
mod tasks;

use std::path::Path;

use osq_core::event::Event;
use osq_core::{Envelope, FeatureError};
use osq_kernel_config::load_config;
use osq_kernel_storage::{ChangeState, StateRecord};
use osq_kernel_sync::TrialMerge;
use osq_kernel_vcs::{GitVcs, Vcs, project_git_root};

use super::args::CHANGE;
use super::text;

/// The default branch a sync takes in when the config names none.
const DEFAULT_BRANCH: &str = "main";

/// Handles a `conflict_found` event against the default branch.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when a git read fails, a
/// task file cannot be read, a stop cannot be recorded, or a marker cannot be
/// written.
///
/// Implements: rust-retry/conflict-reaction
pub(crate) fn run(root: &Path, change: &Path, envelope: &Envelope) -> Result<(), FeatureError> {
    let Event::ConflictFound(conflict) = &envelope.event else {
        return Ok(());
    };
    let config = load_config(root).map_err(|error| text::failed(error.to_string()))?;
    if !config.vcs.enabled {
        return Ok(());
    }
    let no_root = project_git_root(root, &config)
        .map_err(|error| text::failed(error.to_string()))?
        .is_none();
    if no_root {
        return Ok(());
    }
    let tree = change.ancestors().nth(3).unwrap_or(change);
    if tree == root {
        return Ok(());
    }
    let fallback = config
        .vcs
        .default_branch
        .as_deref()
        .unwrap_or(DEFAULT_BRANCH);
    let vcs = GitVcs::new(tree).with_timeouts(&config.timeouts);
    let default = vcs
        .default_branch(fallback)
        .map_err(|error| text::failed(error.to_string()))?;
    if conflict.against != default {
        return Ok(());
    }
    if ChangeState::at(change).has(StateRecord::Regressed(CHANGE)) {
        return Ok(());
    }
    let folder = change.file_name().unwrap_or_default().to_string_lossy();
    let branch = format!("osq/{folder}");
    let paths = TrialMerge::new(tree, &config.timeouts)
        .conflicts(&branch, &default, folder.as_ref())
        .map_err(|error| text::failed(error.to_string()))?;
    if paths.is_empty() {
        return Ok(());
    }
    let relative = relative(tree, change);
    let tasks = tasks::read(change)?;
    let planning = tasks::planning_paths(&relative, &paths, &tasks);
    if !planning.is_empty() {
        return stop::planning(change, &folder, &planning, &default);
    }
    if sync::take(tree, change, &folder, &default, &config, &paths)? {
        let picked = tasks::pick(&tasks, &paths);
        reopen::run(tree, change, &picked, &tasks)?;
    }
    Ok(())
}

/// A path relative to `base`, with POSIX separators.
///
/// Implements: rust-retry/conflict-reaction
fn relative(base: &Path, path: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}
