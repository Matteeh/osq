//! The failure and output texts `land` prints.

use std::fmt::Write;

use osq_core::parse_change_id;

/// The refusal when `vcs` or git is unavailable.
pub(crate) const NEEDS_GIT: &str = "osq land needs vcs.enabled and git";
/// The refusal `sync` makes when `vcs` or git is unavailable.
pub(crate) const SYNC_NEEDS_GIT: &str = "osq sync needs vcs.enabled and git";
/// The refusal `message` makes when `vcs` or git is unavailable.
pub(crate) const MESSAGE_NEEDS_GIT: &str = "osq message needs vcs.enabled and git";
/// The default branch when `vcs.defaultBranch` is unset.
pub(crate) const DEFAULT_BRANCH: &str = "main";

/// The folder's text before its first dash, or the whole name.
///
/// Implements: rust-land/land-commit
pub(crate) fn change_id(folder: &str) -> &str {
    folder.split_once('-').map_or(folder, |(id, _)| id)
}

/// The two lines for a change whose archive the default branch already holds.
///
/// Implements: rust-land/land-lookup
pub(crate) fn landed_nothing(folder: &str) -> String {
    format!("{folder} has already landed; nothing to clean up\n")
}

/// The refusal for a worktree change that has not archived.
///
/// Implements: rust-land/land-lookup
pub(crate) fn not_archived(folder: &str) -> String {
    format!("{folder} has not archived on osq/{folder}")
}

/// The refusal when no osq worktree holds an archived change for `query`.
///
/// Implements: rust-land/land-lookup
pub(crate) fn no_archived(query: &str) -> String {
    match parse_change_id(query, false) {
        Ok(_) => format!("No archived change \"{query}\" in an osq worktree"),
        Err(error) => error.to_string(),
    }
}

/// The sync's refusal when no osq worktree change matches `query`.
///
/// Implements: rust-land/sync-command
pub(crate) fn no_change(query: &str) -> String {
    match parse_change_id(query, false) {
        Ok(_) => format!("No change \"{query}\" runs in an osq worktree"),
        Err(error) => error.to_string(),
    }
}

/// The sync's line after it commits the default branch into the branch.
///
/// Implements: rust-land/sync-command
pub(crate) fn synced(folder: &str, default_branch: &str) -> String {
    format!("Synced osq/{folder} with {default_branch}\n")
}

/// The sync's line when the branch already holds the default branch.
///
/// Implements: rust-land/sync-command
pub(crate) fn already_has(folder: &str, default_branch: &str) -> String {
    format!("osq/{folder} already has {default_branch}\n")
}

/// The refusal when the default branch moved under the land.
///
/// Implements: rust-land/land-commit
pub(crate) fn moved(default_branch: &str, id: &str) -> String {
    format!("{default_branch} moved while landing; run osq land {id} again")
}

/// The refusal when uncommitted files stand where the land writes.
///
/// Implements: rust-land/land-commit
pub(crate) fn blocked(paths: &[String], block: bool, id: &str) -> String {
    let advice = if block {
        "commit or stash them"
    } else {
        "keep them with osq manual \"<why>\", or commit or stash them"
    };
    format!(
        "The checkout has uncommitted changes in files this land writes: {}; {advice}, then run osq land {id} again",
        paths.join(", ")
    )
}

/// The refusal when fetching the default branch from `origin` fails.
///
/// Implements: rust-land/land-publishes
pub(crate) fn fetch_failed(branch: &str, failure: &str) -> String {
    format!("Could not fetch origin/{branch}; nothing was landed\n{failure}")
}

/// The refusal when `origin` changes files with uncommitted edits.
///
/// Implements: rust-land/land-publishes
pub(crate) fn blocked_update(branch: &str, paths: &[String]) -> String {
    format!(
        "Could not update {branch} to origin/{branch}, which changes files with uncommitted edits: {}; nothing was landed",
        paths.join(", ")
    )
}

/// The refusal when `branch` and `origin/<branch>` have diverged.
///
/// Implements: rust-land/land-publishes
pub(crate) fn diverged(branch: &str, change: &str) -> String {
    format!(
        "{branch} and origin/{branch} have diverged; nothing was landed. Merge origin/{branch} into {branch} on the server, then run osq land {change} again"
    )
}

/// The refusal when `origin` rejects a push during the land.
///
/// Implements: rust-land/land-publishes
pub(crate) fn origin_moved(branch: &str, change: &str) -> String {
    format!("origin/{branch} moved while landing; run osq land {change} again")
}

/// The line for a checkout that moved to `origin`'s default branch.
///
/// Implements: rust-land/land-publishes
pub(crate) fn updated(branch: &str) -> String {
    format!("Updated {branch} to origin/{branch}\n")
}

/// The line for a commit pushed to `origin`'s default branch.
///
/// Implements: rust-land/land-publishes
pub(crate) fn pushed(commit: &str, branch: &str) -> String {
    format!("Pushed {commit} to origin/{branch}\n")
}

/// The success lines, the cleanup's line and one `Changed` line per path.
///
/// Implements: rust-land/land-commit
pub(crate) fn landed(
    folder: &str,
    commit: &str,
    root: &std::path::Path,
    changed: &[String],
    cleanup: Option<&str>,
) -> String {
    let mut lines = format!("Landed {folder} as {commit}\n");
    if let Some(line) = cleanup {
        writeln!(lines, "{line}").expect("a string writes");
    }
    writeln!(lines, "Kept branch osq/{folder}").expect("a string writes");
    for path in changed {
        writeln!(lines, "Changed {}", root.join(path).display()).expect("a string writes");
    }
    lines
}
