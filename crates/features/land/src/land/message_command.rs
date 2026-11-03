//! Running `message`: settings, the archived worktree change and its land
//! message.

use std::path::Path;

use osq_core::{FeatureError, Output};
use osq_kernel_config::load_config;
use osq_kernel_storage::read_land_facts;
use osq_kernel_vcs::project_git_root;

use super::{change_archive, checks, failed_in, find, git_vcs, message, text, worktree_changes};

/// The command every failure names.
const MESSAGE: &str = "message";

/// Runs `message` for one query, returning the land message and branch line.
///
/// # Errors
///
/// Returns a `Failed` error with the command `message` for every failure
/// "Message command" names.
///
/// Implements: rust-land/message-command
/// Implements: rust-vcs/project-root-check
pub(crate) fn run(root: &Path, query: &str) -> Result<Output, FeatureError> {
    let config = load_config(root).map_err(|error| failed_in(MESSAGE, error.to_string()))?;
    let repo =
        project_git_root(root, &config).map_err(|error| failed_in(MESSAGE, error.to_string()))?;
    let timeouts = config.timeouts;
    if repo.is_none() {
        return Err(failed_in(MESSAGE, text::MESSAGE_NEEDS_GIT));
    }
    let vcs = git_vcs(root, &timeouts);
    let worktrees = worktree_changes(&vcs, root, MESSAGE)?;
    if let Some(change) = find::active_change(&worktrees, query) {
        return Err(failed_in(MESSAGE, text::not_archived(&change.folder)));
    }
    let Some(change) = find::archived_change(&worktrees, query) else {
        return Err(failed_in(MESSAGE, text::no_archived(query)));
    };
    let facts = read_land_facts(&change_archive(change, &change.folder));
    if let Some(message) = checks::stacked_message(&change.folder, &facts) {
        return Err(failed_in(MESSAGE, message));
    }
    Ok(Output::text(message::format(
        &change.folder,
        &facts,
        change.head.as_deref(),
    ))
    .with_stderr([format!("Branch: osq/{}", change.folder)]))
}
