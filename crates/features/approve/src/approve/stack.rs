//! Working out what a change waits for and recording a stacked approval.

#[path = "stack/approve.rs"]
mod approve;
#[path = "stack/changes.rs"]
mod changes;
#[path = "stack/text.rs"]
mod text;

use std::path::{Path, PathBuf};

use osq_core::FeatureError;
use osq_kernel_config::Config;
use osq_kernel_vcs::{Awaited, AwaitedReads, GitVcs};

use super::failed;

pub(crate) use approve::approve;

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
