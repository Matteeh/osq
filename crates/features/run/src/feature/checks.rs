//! The worktree checks a run makes before its marker refusals.

use std::collections::BTreeSet;
use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::RegressionReason;
use osq_kernel_config::Config;
use osq_kernel_specs::{parse_frontmatter, read_task_file};
use osq_kernel_storage::{ChangeEntry, ChangeState, StateRecord, is_state_path};
use osq_kernel_vcs::{GitVcs, StatusEntry, Vcs};

use super::{commit, halt, scope};

/// The detail an off-branch halt gives a repository with no current branch.
const DETACHED_HEAD: &str = "detached HEAD";

/// Commits the pending verified tasks, then halts the change when its branch or
/// its status is wrong.
///
/// # Errors
///
/// Returns the failed ending of a refused pending commit, or a `Failed` error
/// after recording an `worktree_off_branch` or `worktree_dirty` halt.
///
/// Implements: rust-run/worktree-checks
pub(crate) fn run(root: &Path, entry: &ChangeEntry, config: &Config) -> Result<(), FeatureError> {
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    commit_pending(&vcs, root, entry, config)?;
    let head = vcs.head().map_err(|error| failed(error.to_string()))?;
    let expected = format!("osq/{}", entry.folder);
    if head.branch.as_deref() != Some(expected.as_str()) {
        let detail = head.branch.as_deref().unwrap_or(DETACHED_HEAD);
        halt::record(
            &entry.path,
            RegressionReason::WorktreeOffBranch,
            detail,
            config,
        )?;
        return Err(halt::failure(
            &entry.folder,
            RegressionReason::WorktreeOffBranch,
        ));
    }
    let status = vcs.status().map_err(|error| failed(error.to_string()))?;
    let change = scope::relative(root, &entry.path);
    let dirt = dirt(&status, &change);
    if !dirt.is_empty() {
        halt::record(
            &entry.path,
            RegressionReason::WorktreeDirty,
            &dirt.join("\n"),
            config,
        )?;
        return Err(halt::failure(
            &entry.folder,
            RegressionReason::WorktreeDirty,
        ));
    }
    Ok(())
}

/// Commits every pending done marker that is not a human `manual: true` one.
///
/// # Errors
///
/// Returns a `Failed` error when status, a task file or a commit cannot be read
/// or made.
///
/// Implements: rust-run/worktree-checks
fn commit_pending(
    vcs: &GitVcs,
    root: &Path,
    entry: &ChangeEntry,
    config: &Config,
) -> Result<(), FeatureError> {
    let status = vcs.status().map_err(|error| failed(error.to_string()))?;
    let change = scope::relative(root, &entry.path);
    let state = ChangeState::at(&entry.path);
    for task in pending_done(&status, &change) {
        let text = state.read(StateRecord::Done(&task)).unwrap_or_default();
        if manual(&text) {
            continue;
        }
        let path = entry.path.join("tasks").join(format!("{task}.md"));
        let task_file = read_task_file(&path).map_err(|error| failed(error.to_string()))?;
        commit::verified(root, entry, &task, &task_file, config)?;
    }
    Ok(())
}

/// The done marker tasks status lists as untracked or added, in task order.
///
/// Implements: rust-run/worktree-checks
fn pending_done(status: &[StatusEntry], change: &str) -> Vec<String> {
    scope::pending(status, change, |record| match record {
        StateRecord::Done(task) => Some(task),
        _ => None,
    })
}

/// Whether a done marker's frontmatter holds `manual: true`.
fn manual(text: &str) -> bool {
    parse_frontmatter(text).is_ok_and(|frontmatter| {
        frontmatter
            .data
            .iter()
            .any(|(key, value)| key.as_str() == Some("manual") && value.as_bool() == Some(true))
    })
}

/// Every status path outside the change's `tasks.md` and `.run/`, sorted.
///
/// Implements: rust-run/worktree-checks
fn dirt(status: &[StatusEntry], change: &str) -> Vec<String> {
    let tasks = format!("{change}/tasks.md");
    let prefix = format!("{change}/");
    let mut dirt = BTreeSet::new();
    for entry in status {
        for candidate in std::iter::once(&entry.path).chain(entry.from.iter()) {
            let state = candidate.strip_prefix(&prefix).is_some_and(is_state_path);
            if candidate == &tasks || state {
                continue;
            }
            dirt.insert(candidate.clone());
        }
    }
    dirt.into_iter().collect()
}

/// Builds the failed error for a check that could not read git.
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
