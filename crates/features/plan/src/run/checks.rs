//! The checks `plan <id> --run` makes before it starts a planner.

use std::path::{Path, PathBuf};

use osq_core::{FeatureError, parse_change_id};
use osq_kernel_config::{Config, load_config};
use osq_kernel_storage::{ChangeEntry, ChangeState, Location, changes_named, list_changes};
use osq_kernel_vcs::project_git_root;

/// The change a planner run was accepted for.
pub(crate) struct Accepted {
    /// The root's config.
    pub(crate) config: Config,
    /// The repository's top level, or the root when git is off.
    pub(crate) repo_root: PathBuf,
    /// The checkout's change folder.
    pub(crate) folder: PathBuf,
    /// The change folder's name.
    pub(crate) name: String,
}

/// Runs "Plan run checks" in order on `root` for `id`.
///
/// # Errors
///
/// Returns a `Failed` error for command `plan` naming the first check that
/// refuses the run.
///
/// Implements: rust-plan/plan-run-checks
pub(crate) fn checks(root: &Path, id: &str) -> Result<Accepted, FeatureError> {
    let config = load_config(root).map_err(failed)?;
    let git_root = project_git_root(root, &config).map_err(failed)?;
    if !config.vcs.enabled {
        return Err(failed(NEEDS_VCS));
    }
    if !config.planner_named {
        return Err(failed(NEEDS_PLANNER));
    }
    if !config.planner.harness.is_startable() {
        return Err(failed(format!(
            "`osq plan --run` runs the pi, opencode and claude harnesses only; [planner] names {}",
            config.planner.harness.as_str()
        )));
    }
    let folder = find_active(root, id)?;
    if ChangeState::at(&folder.path).is_approved() {
        return Err(failed(format!(
            "{} is approved; osq plan --run plans an unapproved change only",
            folder.folder
        )));
    }
    if !folder.path.join("plan-prompt.md").is_file() {
        return Err(failed(format!(
            "{} has no plan-prompt.md; run osq plan --next or osq plan <name> --brief first",
            folder.folder
        )));
    }
    Ok(Accepted {
        config,
        repo_root: git_root.unwrap_or_else(|| root.to_path_buf()),
        folder: folder.path.clone(),
        name: folder.folder.clone(),
    })
}

/// Finds the active change folder in the checkout that `id` names.
///
/// Implements: rust-plan/plan-run-checks
fn find_active(root: &Path, id: &str) -> Result<ChangeEntry, FeatureError> {
    let entries = list_changes(root);
    let Ok(change_id) = parse_change_id(id, false) else {
        return Err(no_match(id));
    };
    changes_named(&entries, &change_id, &[Location::Active])
        .into_iter()
        .next()
        .cloned()
        .ok_or_else(|| no_match(id))
}

/// The message for a run that needs version control.
const NEEDS_VCS: &str = "`osq plan --run` needs vcs.enabled";

/// The message for a run that needs a named planner.
const NEEDS_PLANNER: &str =
    "`osq plan --run` needs a [planner] table with harness and model in osq.toml";

/// Builds the refusal for an id no checkout change matches.
///
/// Implements: rust-plan/plan-run-checks
fn no_match(id: &str) -> FeatureError {
    failed(format!(
        "No change matching \"{id}\" in the checkout for osq plan --run"
    ))
}

/// Builds the `plan` command's failure error.
///
/// Implements: rust-plan/plan-run-checks
fn failed(error: impl std::fmt::Display) -> FeatureError {
    FeatureError::failed("plan", error.to_string())
}
