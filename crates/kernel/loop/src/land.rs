//! Listing the archived changes the loop may land, with their land facts.
//!
//! Implements: rust-loop/land-candidates

use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{LandCandidate, LandMode, scope_covers_path};
use osq_kernel_config::Config;
use osq_kernel_specs::{LandField, read_proposal, read_proposal_land};
use osq_kernel_storage::{ChangeEntry, Location, list_changes, read_land_facts};
use osq_kernel_vcs::{GitVcs, Vcs, Worktree};

use crate::pass_input::{PassError, git_enabled_root};

/// The default branch when the config names none.
const DEFAULT_BRANCH: &str = "main";

/// The directory of archived change folders inside a worktree.
const ARCHIVE: &str = "openspec/changes/archive";

/// One archived change an osq worktree holds and that has not landed.
///
/// Implements: rust-loop/land-candidates
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedChange {
    /// The change folder's name.
    pub folder: String,
    /// The candidate the land schedule reads.
    pub candidate: LandCandidate,
    /// The default branch's commit, or none when it names none.
    pub default_tip: Option<String>,
    /// The change's branch commit, or none when it names none.
    pub branch_tip: Option<String>,
}

/// Lists the archived changes of osq worktrees that have not landed.
///
/// # Errors
///
/// Returns [`PassError::Vcs`] when a git read fails.
///
/// Implements: rust-loop/land-candidates
pub fn land_candidates(root: &Path, config: &Config) -> Result<Vec<ArchivedChange>, PassError> {
    if !git_enabled_root(root, config) {
        return Ok(Vec::new());
    }
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let default_branch = default_branch(&vcs, config)?;
    let default_tip = vcs.commit_of(&default_branch).map_err(PassError::Vcs)?;
    let entries = list_changes(root);
    let mut changes = Vec::new();
    for worktree in vcs.worktree_list().map_err(PassError::Vcs)? {
        let change = change_of(
            root,
            config,
            &vcs,
            &default_branch,
            default_tip.as_deref(),
            &entries,
            &worktree,
        )?;
        if let Some(change) = change {
            changes.push(change);
        }
    }
    changes.sort_by(|left, right| compare_names(&left.folder, &right.folder));
    Ok(changes)
}

/// The default branch's name, from the config, the remote or `main`.
fn default_branch(vcs: &GitVcs, config: &Config) -> Result<String, PassError> {
    let fallback = config
        .vcs
        .default_branch
        .as_deref()
        .unwrap_or(DEFAULT_BRANCH);
    vcs.default_branch(fallback).map_err(PassError::Vcs)
}

/// One worktree's unlanded archived change, or none when it is not one.
fn change_of(
    root: &Path,
    config: &Config,
    vcs: &GitVcs,
    default_branch: &str,
    default_tip: Option<&str>,
    entries: &[ChangeEntry],
    worktree: &Worktree,
) -> Result<Option<ArchivedChange>, PassError> {
    let Some(folder) = worktree
        .branch
        .as_deref()
        .and_then(|branch| branch.strip_prefix("osq/"))
    else {
        return Ok(None);
    };
    let path = PathBuf::from(&worktree.path);
    if real_path(&path) == real_path(root) {
        return Ok(None);
    }
    let folder_path = path.join(ARCHIVE).join(folder);
    if !folder_path.is_dir() {
        return Ok(None);
    }
    let archived = format!("{ARCHIVE}/{folder}");
    if vcs
        .path_exists(default_branch, &archived)
        .map_err(PassError::Vcs)?
    {
        return Ok(None);
    }
    let branch = format!("osq/{folder}");
    let branch_tip = vcs.commit_of(&branch).map_err(PassError::Vcs)?;
    let mut candidate = candidate(folder, &folder_path, entries, config.land.default);
    if waits_for_a_person(vcs, default_branch, &branch, &config.land.manual_for)? {
        candidate.mode = LandMode::Manual;
    }
    Ok(Some(ArchivedChange {
        folder: folder.to_owned(),
        candidate,
        default_tip: default_tip.map(str::to_owned),
        branch_tip,
    }))
}

/// Whether a branch changed a path the config keeps for a person to land.
///
/// A branch git cannot compare waits too, since nobody knows what it changed.
fn waits_for_a_person(
    vcs: &GitVcs,
    default_branch: &str,
    branch: &str,
    patterns: &[String],
) -> Result<bool, PassError> {
    if patterns.is_empty() {
        return Ok(false);
    }
    let changed = vcs
        .changed_paths(default_branch, branch)
        .map_err(PassError::Vcs)?;
    Ok(changed.is_none_or(|paths| paths.iter().any(|path| scope_covers_path(patterns, path))))
}

/// The land candidate an archived folder holds.
fn candidate(
    folder: &str,
    path: &Path,
    entries: &[ChangeEntry],
    default_mode: LandMode,
) -> LandCandidate {
    let proposal_path = path.join("proposal.md");
    let text = fs::read_to_string(&proposal_path).ok();
    let mode = text
        .as_deref()
        .map_or(default_mode, |text| proposal_mode(text, default_mode));
    let mut waiting_on = read_proposal(&proposal_path)
        .map(|proposal| proposal.depends_on)
        .unwrap_or_default();
    waiting_on.extend(read_land_facts(path).stacked_on);
    waiting_on.retain(|id| !landed(entries, id));
    LandCandidate {
        id: change_id(folder),
        mode,
        stopped: path
            .join(".run")
            .join("regressed")
            .join("change.md")
            .exists(),
        waiting_on,
        tried: false,
    }
}

/// The land mode a proposal's text names, or the config's default.
fn proposal_mode(text: &str, default_mode: LandMode) -> LandMode {
    match read_proposal_land(text).land {
        LandField::Mode(mode) => mode,
        LandField::Absent | LandField::Invalid => default_mode,
    }
}

/// Whether an archived change has the dependency's id or folder name.
fn landed(entries: &[ChangeEntry], id: &str) -> bool {
    entries
        .iter()
        .any(|entry| entry.location == Location::Archived && archived_matches(entry, id))
}

/// Whether an archived change has the dependency's id or folder name.
fn archived_matches(entry: &ChangeEntry, id: &str) -> bool {
    entry.folder == id || leading_digits(&entry.folder) == id
}

/// A folder's id: its leading digits, or its name without any.
fn change_id(folder: &str) -> String {
    let digits = leading_digits(folder);
    if digits.is_empty() {
        folder.to_owned()
    } else {
        digits
    }
}

/// The leading digits of a folder name, or empty text without any.
fn leading_digits(name: &str) -> String {
    name.chars().take_while(char::is_ascii_digit).collect()
}

/// The path with its symlinks resolved, or the path as given.
fn real_path(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Orders two folder names by leading number first, then by name.
fn compare_names(left: &str, right: &str) -> Ordering {
    match (leading_number(left), leading_number(right)) {
        (Some(a), Some(b)) => a.cmp(&b).then_with(|| left.cmp(right)),
        _ => left.cmp(right),
    }
}

/// The number a folder name leads with, or none when it leads with no digit.
fn leading_number(name: &str) -> Option<u128> {
    leading_digits(name).parse().ok()
}
