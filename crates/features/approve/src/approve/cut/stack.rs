//! Cutting a stacked approval into its branch and worktree.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{DependencyState, parse_stacked_on};
use osq_kernel_config::Config;
use osq_kernel_storage::{ChangeState, StateRecord};
use osq_kernel_vcs::{GitVcs, Vcs, read_dependency_state, stacked_root};

use crate::approve::worktree;

/// The change's leading digits, or its whole name when it leads with none.
///
/// Implements: rust-approve/stacked-cut
pub(super) fn id(folder: &str) -> String {
    worktree::text::change_id(folder).to_owned()
}

/// Cuts `copy` into `osq/<folder>` at `base`, giving the worktree's path.
///
/// # Errors
///
/// Returns the message of the step that failed, keeping the branch, the
/// worktree it added and the stacked approval.
///
/// Implements: rust-approve/stacked-cut
pub(super) fn cut(
    root: &Path,
    repo: &Path,
    home: &Path,
    config: &Config,
    checkout: &GitVcs,
    copy: &Path,
    base: &str,
) -> Result<PathBuf, String> {
    let folder = folder_of(copy)?;
    if config.vcs.author.as_deref().is_none() {
        return Err("vcs.author is required when vcs.enabled is true".to_owned());
    }
    let branch = format!("osq/{folder}");
    let worktree = worktree::path::worktree(&config.vcs, repo, &folder);
    create_branch(checkout, &branch, base)?;
    add_worktree(root, repo, checkout, &branch, &worktree, config)?;
    if let Some(command) = &config.vcs.prepare {
        worktree::prepare::run(&worktree, command, &config.timeouts)?;
    }
    let approved = StateRecord::Approval.path_in(&format!("openspec/changes/{folder}"));
    if !checkout
        .path_exists(&branch, &approved)
        .map_err(|error| error.to_string())?
    {
        write_copy(&folder, copy, &worktree, config, checkout, repo, home)?;
    }
    worktree::copy::remove(&stacked_root(&config.vcs, repo, home).join(&folder))
        .map_err(|error| error.to_string())?;
    Ok(worktree)
}

/// The copied change folder's name.
fn folder_of(copy: &Path) -> Result<String, String> {
    copy.file_name()
        .and_then(std::ffi::OsStr::to_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("cannot name the stacked copy {}", copy.display()))
}

/// Creates `branch` at `base` unless that branch already exists.
fn create_branch(checkout: &GitVcs, branch: &str, base: &str) -> Result<(), String> {
    let exists = checkout
        .list_branches(branch)
        .map_err(|error| error.to_string())?
        .iter()
        .any(|found| found == branch);
    if exists {
        return Ok(());
    }
    checkout
        .create_branch(branch, base)
        .map_err(|error| error.to_string())
}

/// Adds `worktree` for `branch` unless a worktree already has that branch.
fn add_worktree(
    root: &Path,
    repo: &Path,
    checkout: &GitVcs,
    branch: &str,
    worktree: &Path,
    config: &Config,
) -> Result<(), String> {
    let checked_out = checkout
        .worktree_list()
        .map_err(|error| error.to_string())?
        .into_iter()
        .any(|entry| entry.branch.as_deref() == Some(branch));
    if checked_out {
        return Ok(());
    }
    if let Some(parent) = worktree.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    checkout
        .worktree_add(&worktree.to_string_lossy(), branch)
        .map_err(|error| error.to_string())?;
    let recorder = worktree::record::Recorder::new(repo, &config.timeouts)?;
    recorder.record("worktree-add", root);
    Ok(())
}

/// Replaces the worktree's change folder with `copy`, drops unapproved overlap
/// lines, writes the base record and commits it.
fn write_copy(
    folder: &str,
    copy: &Path,
    worktree: &Path,
    config: &Config,
    checkout: &GitVcs,
    repo: &Path,
    home: &Path,
) -> Result<(), String> {
    let target = worktree.join("openspec").join("changes").join(folder);
    worktree::copy::replace(copy, &target).map_err(|error| error.to_string())?;
    drop_unapproved_overlaps(&target, config, checkout, repo, home)?;
    write_base(&target, worktree, config)?;
    worktree::commit_change(worktree, folder, config, &config.timeouts)
        .map_err(|error| error.to_string())
}

/// Drops every overlap line of `target`'s stacked-on record whose folder reads
/// unapproved, keeping every other byte and writing nothing when none is
/// dropped.
///
/// Implements: rust-approve/stacked-cut
fn drop_unapproved_overlaps(
    target: &Path,
    config: &Config,
    checkout: &GitVcs,
    repo: &Path,
    home: &Path,
) -> Result<(), String> {
    let state = ChangeState::at(target);
    let Some(text) = state.read(StateRecord::StackedOn) else {
        return Ok(());
    };
    let mut kept = String::with_capacity(text.len());
    let mut dropped = false;
    let mut states: BTreeMap<String, DependencyState> = BTreeMap::new();
    for segment in text.split_inclusive('\n') {
        let overlap = parse_stacked_on(segment)
            .into_iter()
            .next()
            .filter(|line| line.overlap.is_some());
        let drop = if let Some(line) = overlap {
            let state = if let Some(state) = states.get(&line.folder) {
                state.clone()
            } else {
                let state = read_dependency_state(checkout, &config.vcs, repo, home, &line.folder)
                    .map_err(|error| error.to_string())?;
                states.insert(line.folder.clone(), state.clone());
                state
            };
            state == DependencyState::Unapproved
        } else {
            false
        };
        if drop {
            dropped = true;
        } else {
            kept.push_str(segment);
        }
    }
    if dropped {
        state
            .write(StateRecord::StackedOn, &kept)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Writes the worktree's HEAD commit and a newline to `target`'s base record.
fn write_base(target: &Path, worktree: &Path, config: &Config) -> Result<(), String> {
    let head = GitVcs::new(worktree)
        .with_timeouts(&config.timeouts)
        .head()
        .map_err(|error| error.to_string())?;
    let base = format!("{}\n", head.sha.unwrap_or_default());
    ChangeState::at(target)
        .write(StateRecord::Base, &base)
        .map_err(|error| error.to_string())
}
