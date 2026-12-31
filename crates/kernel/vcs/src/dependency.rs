//! Reading a change's dependency state and a stacked approval's next step.
//!
//! TypeScript's `readDependencyState` and `decideStackCut` are split in Rust:
//! the pure decision lives in core, and this module does the reads it needs,
//! so approve and the loop share one reader (ADR 023).

use std::path::{Path, PathBuf};

use osq_core::{
    DependencyState, StackCut, decide_stack_cut, parse_stacked_on, stack_archive_checks,
};
use osq_kernel_config::VcsConfig;

use crate::stacked::stacked_root;
use crate::{GitVcs, Vcs, VcsError};

/// The default branch when neither origin nor the config names one.
const FALLBACK_BRANCH: &str = "main";

/// The repository's default branch, as `read_dependency_state` reads it.
pub(crate) fn default_branch(vcs: &GitVcs, config: &VcsConfig) -> Result<String, VcsError> {
    let fallback = config.default_branch.as_deref().unwrap_or(FALLBACK_BRANCH);
    vcs.default_branch(fallback)
}

/// The `.run/stacked-on` text of `folder`, or none when it cannot be read.
pub(crate) fn read_stacked_on(folder: &Path) -> Option<String> {
    std::fs::read_to_string(folder.join(".run/stacked-on")).ok()
}

/// Reads the state of the change `folder`, as TypeScript's
/// `readDependencyState` does.
///
/// It gives [`DependencyState::Landed`] when the default branch holds the
/// change's archive, the state its `osq/` branch shows when that branch
/// exists, and otherwise the first approval marker a stacked copy, the
/// checkout or its archive holds.
///
/// # Errors
///
/// Returns a [`VcsError`] as it is when a git read fails.
///
/// Implements: rust-vcs/dependency-state
pub fn read_dependency_state(
    vcs: &GitVcs,
    config: &VcsConfig,
    repo: &Path,
    home: &Path,
    folder: &str,
) -> Result<DependencyState, VcsError> {
    let changes = format!("openspec/changes/{folder}");
    let archive = format!("openspec/changes/archive/{folder}");
    let default = default_branch(vcs, config)?;
    if vcs.path_exists(&default, &archive)? {
        return Ok(DependencyState::Landed);
    }
    // Read the stacked copy's marker before looking for the branch: a stacked
    // cut commits the approval on the branch before it removes the stacked
    // copy, so reading it later would see `Unapproved` in the middle of a cut.
    let stacked = read_trimmed(&stacked_marker(config, repo, home, folder));
    let branch = format!("osq/{folder}");
    if branch_exists(vcs, &branch)? {
        return match branch_state(vcs, &branch, &changes, &archive)? {
            DependencyState::Unapproved => {
                Ok(stacked.map_or(DependencyState::Unapproved, DependencyState::Approved))
            }
            state => Ok(state),
        };
    }
    let approved = stacked.or_else(|| on_disk(repo, folder));
    Ok(approved.map_or(DependencyState::Unapproved, DependencyState::Approved))
}

/// The state of a folder whose `osq/` branch exists, by exact name.
///
fn branch_state(
    vcs: &GitVcs,
    branch: &str,
    changes: &str,
    archive: &str,
) -> Result<DependencyState, VcsError> {
    if let Some(hash) = vcs.show(branch, &format!("{archive}/.run/approved"))? {
        return Ok(DependencyState::Archived(hash.trim().to_owned()));
    }
    if let Some(hash) = vcs.show(branch, &format!("{changes}/.run/approved"))? {
        return Ok(DependencyState::Approved(hash.trim().to_owned()));
    }
    Ok(DependencyState::Unapproved)
}

/// Whether the branch `branch` exists by exact name.
///
fn branch_exists(vcs: &GitVcs, branch: &str) -> Result<bool, VcsError> {
    Ok(vcs
        .list_branches(branch)?
        .iter()
        .any(|found| found == branch))
}

/// The stacked copy's approval marker for `folder`.
fn stacked_marker(config: &VcsConfig, repo: &Path, home: &Path, folder: &str) -> PathBuf {
    stacked_root(config, repo, home)
        .join(folder)
        .join("openspec/changes")
        .join(folder)
        .join(".run/approved")
}

/// The trimmed hash the first approval marker in the checkout holds, or none.
fn on_disk(repo: &Path, folder: &str) -> Option<String> {
    let changes = repo.join("openspec").join("changes");
    let candidates = [
        changes.join(folder).join(".run/approved"),
        changes.join("archive").join(folder).join(".run/approved"),
    ];
    candidates.iter().find_map(|path| read_trimmed(path))
}

/// One file's text without its surrounding whitespace, or none when it cannot
/// be read.
///
fn read_trimmed(path: &Path) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|text| text.trim().to_owned())
}

/// Reads what the stacked copy at `copy` does next, as TypeScript's
/// `decideStackCut` callers do.
///
/// With no `.run/stacked-on` file it gives [`StackCut::Wait`], since approval
/// writes that file last. Otherwise it reads every line's dependency state,
/// the archives each archived dependency's branch must hold, and the default
/// branch, and gives core's decision for the folder's id.
///
/// # Errors
///
/// Returns a [`VcsError`] as it is when a git read fails.
///
/// Implements: rust-vcs/stack-cut-read
pub fn read_stack_cut(
    vcs: &GitVcs,
    config: &VcsConfig,
    repo: &Path,
    home: &Path,
    copy: &Path,
) -> Result<StackCut, VcsError> {
    let Some(text) = read_stacked_on(copy) else {
        return Ok(StackCut::Wait);
    };
    let lines = parse_stacked_on(&text);
    let mut states = Vec::with_capacity(lines.len());
    for line in &lines {
        states.push(read_dependency_state(
            vcs,
            config,
            repo,
            home,
            &line.folder,
        )?);
    }
    let mut held = Vec::new();
    for (candidate, other) in stack_archive_checks(&lines, &states) {
        let branch = format!("osq/{candidate}");
        if vcs.path_exists(&branch, &format!("openspec/changes/archive/{other}"))? {
            held.push((candidate, other));
        }
    }
    let default = default_branch(vcs, config)?;
    let folder = copy
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or_default();
    Ok(decide_stack_cut(
        &leading_id(folder),
        &lines,
        &states,
        &default,
        &held,
    ))
}

/// A folder's leading digits, or the whole name when it leads with none.
///
fn leading_id(folder: &str) -> String {
    let digits: String = folder.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        folder.to_owned()
    } else {
        digits
    }
}
