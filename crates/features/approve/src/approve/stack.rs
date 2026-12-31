//! Working out what a change waits for and recording a stacked approval.

#[path = "stack/approve.rs"]
mod approve;
#[path = "stack/changes.rs"]
mod changes;
#[path = "stack/text.rs"]
mod text;

use std::path::{Path, PathBuf};

use osq_core::{FeatureError, parse_change_id};
use osq_kernel_config::Config;
use osq_kernel_storage::{ChangeState, StateRecord};
use osq_kernel_vcs::{Awaited, AwaitedReads, GitVcs, Vcs};

use super::failed;

pub(crate) use approve::approve;

/// Reopens a halted stacked copy as a draft, or refuses a cut already under way.
///
/// # Errors
///
/// Returns a `Failed` error with the command `approve` when a git read or the
/// withdrawal fails, or with the retry refusal when the cut branch exists.
///
/// Implements: rust-approve/halted-stacked-approval
pub(crate) fn reopen_halted(root: &Path, config: &Config, query: &str) -> Result<(), FeatureError> {
    let Ok(id) = parse_change_id(query, false) else {
        return Ok(());
    };
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let mut folders = crate::reject::stacked::folders(root, config, &vcs, "approve")?;
    folders.sort();
    for path in folders {
        let Some(folder) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !id.names(folder) {
            continue;
        }
        let copy = path.join("openspec").join("changes").join(folder);
        if !copy.is_dir() {
            continue;
        }
        if !ChangeState::new(&path, folder).has(StateRecord::Regressed("change")) {
            continue;
        }
        if root.join("openspec").join("changes").join(folder).exists() {
            continue;
        }
        let branch = format!("osq/{folder}");
        let exists = vcs
            .list_branches(&branch)
            .map_err(|error| failed(&error.to_string()))?
            .iter()
            .any(|found| found == &branch);
        if exists {
            return Err(failed(&text::halted_cut(folder)));
        }
        crate::reject::stacked::withdraw(root, &path, folder)
            .map_err(|error| failed(&error.to_string()))?;
        return Ok(());
    }
    Ok(())
}

/// The entries `folder` at `path` waits for: declared dependencies, then its
/// own overlap lines that still await.
///
/// # Errors
///
/// Returns a `Failed` error with the command `approve` and the display of a
/// git error when a read fails.
///
/// Implements: rust-approve/stacked-approval
pub(crate) fn awaited(
    root: &Path,
    config: &Config,
    repo: &Path,
    path: &Path,
    folder: &str,
) -> Result<Vec<Awaited>, FeatureError> {
    let vcs = GitVcs::new(repo).with_timeouts(&config.timeouts);
    let entries = changes::list(root, config, &vcs)?;
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let reads = AwaitedReads::new(&vcs, &config.vcs, repo, &home, &entries)
        .map_err(|error| failed(&error.to_string()))?;
    reads
        .for_approval(path, folder)
        .map_err(|error| failed(&error.to_string()))
}
