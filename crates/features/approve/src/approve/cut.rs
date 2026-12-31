//! Cutting one stacked approval into its branch and worktree, waiting, or halting it.

mod halt;
mod stack;

use std::path::{Path, PathBuf};

use osq_core::event::RegressionReason;
use osq_core::{FeatureError, StackCut, parse_change_id};
use osq_kernel_config::{Config, load_config};
use osq_kernel_storage::{ChangeState, StateRecord};
use osq_kernel_vcs::{GitVcs, project_git_root, read_stack_cut, stacked_root};

use super::failed;

/// Runs `approve <query> --cut` for one stacked approval.
///
/// # Errors
///
/// Returns a `Failed` error with the command `approve` when `osq.toml` cannot be
/// read, when the root sits below its repository's top level, when git is off,
/// when no stacked approval matches, when the stacked copy is halted, when a
/// git read fails, and when a halt or a step of the cut fails.
///
/// Implements: rust-approve/stacked-cut
pub(crate) fn run(root: &Path, query: &str) -> Result<String, FeatureError> {
    let config = load_config(root).map_err(|error| failed(&error.to_string()))?;
    let Some(repo) = project_git_root(root, &config).map_err(|error| failed(&error.to_string()))?
    else {
        return Err(failed("stacked approvals need vcs.enabled"));
    };
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let (folder, copy) = find(&stacked_root(&config.vcs, &repo, &home), query)?;
    let id = stack::id(&folder);
    if ChangeState::at(&copy).has(StateRecord::Regressed("change")) {
        return Err(failed(&format!(
            "{folder} is halted; approve {query} again"
        )));
    }
    let vcs = GitVcs::new(&repo).with_timeouts(&config.timeouts);
    let decision = read_stack_cut(&vcs, &config.vcs, &repo, &home, &copy)
        .map_err(|error| failed(&error.to_string()))?;
    match decision {
        StackCut::Wait => Ok(format!("{folder} waits for its dependencies\n")),
        StackCut::Halt { reason, detail } => Err(halted(&copy, &id, reason, &detail, &config)),
        StackCut::Cut { base } => stack::cut(root, &repo, &home, &config, &vcs, &copy, &base)
            .map(|worktree| {
                format!(
                    "stacked {folder} on {base}: worktree {}\n",
                    worktree.display()
                )
            })
            .map_err(|message| {
                halted(
                    &copy,
                    &id,
                    RegressionReason::StackCutFailed,
                    &message,
                    &config,
                )
            }),
    }
}

/// Finds the stacked copy the id in `query` names under `stacked`.
///
/// Implements: rust-approve/stacked-cut
fn find(stacked: &Path, query: &str) -> Result<(String, PathBuf), FeatureError> {
    let id = parse_change_id(query, false)
        .map_err(|_| failed(&format!("no stacked approval matches \"{query}\"")))?;
    for folder in folder_names(stacked) {
        if !id.names(&folder) {
            continue;
        }
        let copy = stacked
            .join(&folder)
            .join("openspec")
            .join("changes")
            .join(&folder);
        if copy.is_dir() {
            return Ok((folder, copy));
        }
    }
    Err(failed(&format!("no stacked approval matches \"{query}\"")))
}

/// The folders directly under `stacked`, in byte order.
fn folder_names(stacked: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(stacked) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Writes the halt `reason` and `detail` for `copy`, then returns the failure
/// that names it.
///
/// Implements: rust-approve/stacked-cut
fn halted(
    copy: &Path,
    id: &str,
    reason: RegressionReason,
    detail: &str,
    config: &Config,
) -> FeatureError {
    match halt::record(copy, reason, detail, config) {
        Ok(()) => failed(&format!("spec {id} halted ({})", reason.as_str())),
        Err(error) => error,
    }
}
