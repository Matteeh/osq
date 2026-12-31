//! Rebuilding the worktrees of approved changes whose folders are missing.
//!
//! Implements: rust-loop/worktree-rebuild

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use osq_core::Seal;
use osq_kernel_config::{Config, Timeouts};
use osq_kernel_harnesses::{VerifyRequest, run_verify};
use osq_kernel_storage::StateRecord;
use osq_kernel_vcs::{
    GitVcs, Vcs, VcsError, Worktree, append_tree_record, project_git_root, stacked_root,
};

use crate::pass_input::PassError;

#[path = "pass/time.rs"]
#[allow(
    clippy::duplicate_mod,
    reason = "the loop's pass module already loads the shared time module"
)]
mod time;

/// The prefix every change branch carries.
const BRANCH_PREFIX: &str = "osq/";

/// What rebuilding one missing worktree gave.
///
/// Implements: rust-loop/worktree-rebuild
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorktreeOutcome {
    /// The worktree was added, and its prepare command, if any, succeeded.
    Rebuilt,
    /// The branch holds no approved change, so nothing was written.
    NoSeal,
    /// Rebuilding failed with this message; nothing was rolled back.
    Failed(String),
}

/// One missing worktree and what rebuilding it gave.
///
/// Implements: rust-loop/worktree-rebuild
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorktreeRebuild {
    /// The change folder's name.
    pub folder: String,
    /// The path the worktree lives at.
    pub path: PathBuf,
    /// What rebuilding the worktree gave.
    pub outcome: WorktreeOutcome,
}

impl fmt::Display for WorktreeRebuild {
    /// Writes the line a rebuild reports.
    ///
    /// Implements: rust-loop/worktree-rebuild
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.outcome {
            WorktreeOutcome::Rebuilt => write!(
                formatter,
                "recreated worktree {} for {}",
                self.path.display(),
                self.folder
            ),
            WorktreeOutcome::NoSeal => write!(
                formatter,
                "worktree of {} not recreated: osq/{} holds no approved change",
                self.folder, self.folder
            ),
            WorktreeOutcome::Failed(message) => write!(
                formatter,
                "failed to recreate worktree {} for {}: {message}",
                self.path.display(),
                self.folder
            ),
        }
    }
}

/// Rebuilds the worktree of each `osq/` branch whose folder is missing.
///
/// # Errors
///
/// Returns [`PassError::Vcs`] when a listing, prune or tree record read fails.
///
/// Implements: rust-loop/worktree-rebuild
pub fn rebuild_worktrees(
    root: &Path,
    config: &Config,
    home: &Path,
) -> Result<Vec<WorktreeRebuild>, PassError> {
    if !config.vcs.enabled {
        return Ok(Vec::new());
    }
    let Some(repo) = project_git_root(root, config).ok().flatten() else {
        return Ok(Vec::new());
    };
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let branches = vcs.list_branches(BRANCH_PREFIX).map_err(PassError::Vcs)?;
    let worktrees = vcs.worktree_list().map_err(PassError::Vcs)?;
    let gone = worktrees.iter().any(worktree_gone);
    let missing = missing_branches(&branches, &worktrees);
    if missing.is_empty() {
        return Ok(Vec::new());
    }
    let record = vcs.tree_record_path().map_err(PassError::Vcs)?;
    if gone {
        vcs.worktree_prune().map_err(PassError::Vcs)?;
        record_write(record.as_deref(), "worktree-prune", root);
    }
    let mut rebuilds = Vec::with_capacity(missing.len());
    for branch in missing {
        let folder = branch
            .strip_prefix(BRANCH_PREFIX)
            .unwrap_or(branch.as_str());
        let worktree = worktree_path(config, &repo, home, folder);
        let outcome = rebuild_one(
            &vcs,
            &branch,
            folder,
            &worktree,
            config,
            record.as_deref(),
            root,
        );
        rebuilds.push(WorktreeRebuild {
            folder: folder.to_owned(),
            path: worktree,
            outcome,
        });
    }
    Ok(rebuilds)
}

/// The path approve gives the worktree of `folder`.
fn worktree_path(config: &Config, repo: &Path, home: &Path, folder: &str) -> PathBuf {
    let stacked = stacked_root(&config.vcs, repo, home);
    let parent = stacked
        .parent()
        .map_or_else(|| stacked.clone(), Path::to_path_buf);
    parent.join(folder)
}

/// Whether a worktree's folder is not a directory.
fn worktree_gone(worktree: &Worktree) -> bool {
    !Path::new(&worktree.path).is_dir()
}

/// The branches with no live worktree, in the listed order.
fn missing_branches(branches: &[String], worktrees: &[Worktree]) -> Vec<String> {
    let mut by_branch = BTreeMap::new();
    for worktree in worktrees {
        if let Some(branch) = &worktree.branch {
            by_branch.insert(branch.as_str(), worktree);
        }
    }
    branches
        .iter()
        .filter(|branch| {
            by_branch
                .get(branch.as_str())
                .is_none_or(|worktree| worktree_gone(worktree))
        })
        .cloned()
        .collect()
}

/// Rebuilds one missing worktree, never rolling back a failure.
fn rebuild_one(
    vcs: &GitVcs,
    branch: &str,
    folder: &str,
    worktree: &Path,
    config: &Config,
    record: Option<&Path>,
    root: &Path,
) -> WorktreeOutcome {
    match has_seal(vcs, branch, folder) {
        Ok(false) => return WorktreeOutcome::NoSeal,
        Ok(true) => {}
        Err(error) => return WorktreeOutcome::Failed(error.to_string()),
    }
    if let Err(message) = add(vcs, worktree, branch, record, root) {
        return WorktreeOutcome::Failed(message);
    }
    let Some(command) = config.vcs.prepare.as_deref() else {
        return WorktreeOutcome::Rebuilt;
    };
    match prepare(worktree, branch, command, &config.timeouts) {
        Ok(()) => WorktreeOutcome::Rebuilt,
        Err(message) => WorktreeOutcome::Failed(message),
    }
}

/// Whether the branch's tip holds a seal core reads.
fn has_seal(vcs: &GitVcs, branch: &str, folder: &str) -> Result<bool, VcsError> {
    let path = format!("openspec/changes/{}", StateRecord::Approval.path_in(folder));
    match vcs.show(branch, &path)? {
        Some(text) => Ok(Seal::parse(&text).is_ok()),
        None => Ok(false),
    }
}

/// Creates the worktree's parent folders, adds the worktree and records it.
fn add(
    vcs: &GitVcs,
    worktree: &Path,
    branch: &str,
    record: Option<&Path>,
    root: &Path,
) -> Result<(), String> {
    let parent = worktree
        .parent()
        .map_or_else(|| worktree.to_path_buf(), Path::to_path_buf);
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    vcs.worktree_add(&worktree.to_string_lossy(), branch)
        .map_err(|error| error.to_string())?;
    record_write(record, "worktree-add", root);
    Ok(())
}

/// Runs `vcs.prepare` in the new worktree.
fn prepare(
    worktree: &Path,
    branch: &str,
    command: &str,
    timeouts: &Timeouts,
) -> Result<(), String> {
    let request = VerifyRequest {
        command: command.to_owned(),
        cwd: worktree.to_path_buf(),
        source_env: std::env::vars().collect(),
        configured_env: Vec::new(),
        agent_env: Vec::new(),
        change: None,
        diff: None,
        extra_env: BTreeMap::new(),
        timeout: Some(timeouts.verify_timeout),
        kill_grace: timeouts.harness_kill_grace,
    };
    match run_verify(&request) {
        Ok(outcome) if outcome.exit_code == 0 => Ok(()),
        Ok(outcome) => Err(prepare_failed(worktree, branch, &outcome.output)),
        Err(error) => Err(prepare_failed(worktree, branch, &error.to_string())),
    }
}

/// The message for a prepare that failed after the worktree was added.
fn prepare_failed(worktree: &Path, branch: &str, output: &str) -> String {
    format!(
        "prepare failed in worktree {} on branch {branch}:\n{output}",
        worktree.display()
    )
}

/// Appends one tree record line when the record path was read.
fn record_write(path: Option<&Path>, op: &str, root: &Path) {
    if let Some(path) = path {
        let now = time::format_utc(time::now_ms());
        append_tree_record(path, &now, op, root);
    }
}
