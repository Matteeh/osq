//! Keeping a publishing land equal to the default branch on `origin`.

use osq_core::FeatureError;
use osq_kernel_vcs::{FastForward, GitVcs, Push, Vcs};

use super::{checks, failed, text};

/// The remote a publishing land talks to.
const ORIGIN: &str = "origin";

/// What a publishing land knows of `origin` while it runs.
pub(crate) struct Publish {
    /// The commit `origin` named at the fetch.
    remote: String,
    /// The default branch on both sides.
    branch: String,
    /// The change as the command named it.
    change: String,
    /// The output lines gathered so far.
    lines: String,
}

impl Publish {
    /// Refuses another branch, fetches `origin` and catches the checkout up.
    ///
    /// # Errors
    ///
    /// Returns a `Failed` error with the command `land` for each stop "Land
    /// publishes" names before the change is looked up.
    ///
    /// Implements: rust-land/land-publishes
    pub(crate) fn catch_up(vcs: &GitVcs, branch: &str, change: &str) -> Result<Self, FeatureError> {
        let head = vcs.head().map_err(|error| failed(error.to_string()))?;
        if let Some(message) = checks::checkout_branch(branch, head.branch.as_deref()) {
            return Err(failed(message));
        }
        let remote = vcs
            .fetch_branch(ORIGIN, branch)
            .map_err(|error| failed(text::fetch_failed(branch, &error.to_string())))?;
        let mut publish = Self {
            remote,
            branch: branch.to_owned(),
            change: change.to_owned(),
            lines: String::new(),
        };
        publish.update_checkout(vcs, head.sha.as_deref())?;
        Ok(publish)
    }

    /// Pushes the land's commit to `origin` before the checkout moves to it.
    ///
    /// # Errors
    ///
    /// Returns the moved-origin refusal when `origin` rejects the push and the
    /// git failure for every other failure.
    ///
    /// Implements: rust-land/land-publishes
    pub(crate) fn push_land(&mut self, vcs: &GitVcs, commit: &str) -> Result<(), FeatureError> {
        self.push(vcs, commit)
    }

    /// Pushes the checkout's commit when `origin` does not have it.
    ///
    /// # Errors
    ///
    /// Returns the moved-origin refusal when `origin` rejects the push and the
    /// git failure for every other failure.
    ///
    /// Implements: rust-land/land-publishes
    pub(crate) fn push_checkout(&mut self, vcs: &GitVcs, commit: &str) -> Result<(), FeatureError> {
        if self.remote == commit {
            return Ok(());
        }
        self.push(vcs, commit)
    }

    /// The output lines gathered so far.
    pub(crate) fn lines(&self) -> &str {
        &self.lines
    }

    /// Moves the checkout when `origin` is ahead, or refuses the divergence.
    ///
    /// Implements: rust-land/land-publishes
    fn update_checkout(&mut self, vcs: &GitVcs, local: Option<&str>) -> Result<(), FeatureError> {
        let Some(local) = local else {
            return Err(self.diverged());
        };
        if local == self.remote {
            return Ok(());
        }
        let behind = vcs
            .is_ancestor(local, &self.remote)
            .map_err(|error| failed(error.to_string()))?;
        if behind {
            return self.advance_checkout(vcs);
        }
        let ahead = vcs
            .is_ancestor(&self.remote, local)
            .map_err(|error| failed(error.to_string()))?;
        if ahead { Ok(()) } else { Err(self.diverged()) }
    }

    /// Fast-forwards the checkout to `origin`'s commit, keeping the output line.
    ///
    /// Implements: rust-land/land-publishes
    fn advance_checkout(&mut self, vcs: &GitVcs) -> Result<(), FeatureError> {
        match vcs
            .fast_forward(&self.remote)
            .map_err(|error| failed(error.to_string()))?
        {
            FastForward::Done { .. } => {
                self.lines.push_str(&text::updated(&self.branch));
                Ok(())
            }
            FastForward::Blocked { paths } => {
                Err(failed(text::blocked_update(&self.branch, &paths)))
            }
        }
    }

    /// Pushes `commit` to `origin` and records its output line.
    ///
    /// Implements: rust-land/land-publishes
    fn push(&mut self, vcs: &GitVcs, commit: &str) -> Result<(), FeatureError> {
        let pushed = vcs
            .push_branch(ORIGIN, commit, &self.branch)
            .map_err(|error| failed(error.to_string()))?;
        match pushed {
            Push::Done => {
                self.lines.push_str(&text::pushed(commit, &self.branch));
                Ok(())
            }
            Push::Rejected => Err(failed(text::origin_moved(&self.branch, &self.change))),
        }
    }

    /// The refusal when the checkout and `origin` have diverged.
    fn diverged(&self) -> FeatureError {
        failed(text::diverged(&self.branch, &self.change))
    }
}
