//! The shared trial merge that joins landed bases before looking for conflicts.

use std::path::Path;

use osq_kernel_config::Timeouts;
use osq_kernel_vcs::{GitVcs, Vcs, VcsError};

use crate::sync_bridge;

/// The committer name every trial bridge commit carries.
const NAME: &str = "osq";
/// The committer email every trial bridge commit carries.
const EMAIL: &str = "osq@noreply.invalid";
/// The author every trial bridge commit is passed to `sync_bridge`.
const AUTHOR: &str = "osq <osq@noreply.invalid>";
/// The fixed date every trial bridge commit carries.
const DATE: &str = "2000-01-01T00:00:00Z";

/// The shared trial merge: joins each side to the landed tip the other was
/// built on before asking git for conflicts.
#[derive(Clone, Debug)]
pub struct TrialMerge {
    /// The git port every bridge commit and trial merge runs through.
    vcs: GitVcs,
}

impl TrialMerge {
    /// Builds a trial merge at `root`, bounded by `timeouts`.
    ///
    /// The git port carries a fixed identity, date and unsigned commit config
    /// so a bridge needs no identity, no signature and no new object on a
    /// later pass.
    ///
    /// Implements: rust-sync/trial-merge-with-landed-bases
    #[must_use]
    pub fn new(root: &Path, timeouts: &Timeouts) -> Self {
        let vcs = GitVcs::new(root)
            .with_timeouts(timeouts)
            .with_env("GIT_COMMITTER_NAME", NAME)
            .with_env("GIT_COMMITTER_EMAIL", EMAIL)
            .with_env("GIT_AUTHOR_DATE", DATE)
            .with_env("GIT_COMMITTER_DATE", DATE)
            .with_env("GIT_CONFIG_COUNT", "1")
            .with_env("GIT_CONFIG_KEY_0", "commit.gpgSign")
            .with_env("GIT_CONFIG_VALUE_0", "false");
        Self { vcs }
    }

    /// The paths a merge of `theirs` into `ours` would leave conflicted.
    ///
    /// Each side is joined to the landed tip the other was built on before the
    /// trial merge runs, so a landed change is not seen on both sides.
    ///
    /// # Errors
    ///
    /// Returns the [`VcsError`] a bridge commit or the trial merge gives.
    ///
    /// Implements: rust-sync/trial-merge-with-landed-bases
    pub fn conflicts(
        &self,
        ours: &str,
        theirs: &str,
        folder: &str,
    ) -> Result<Vec<String>, VcsError> {
        let into = sync_bridge(&self.vcs, ours, theirs, folder, AUTHOR)?;
        let from = sync_bridge(&self.vcs, theirs, ours, folder, AUTHOR)?;
        self.vcs.trial_merge(&into, &from)
    }
}
