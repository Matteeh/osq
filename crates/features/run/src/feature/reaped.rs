//! Reacting to a reaped lock by recording the task dead.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::{DeadReason, Event, LockReapedData};
use osq_core::{FeatureError, Reaction};
use osq_kernel_config::load_config;
use osq_kernel_storage::{ChangeEntry, Location};

use super::{dead, ended, lock, scope, text, time, worktree};

/// One running lock as the reaction reads it.
struct Locked {
    /// The pid the lock records, or zero when it does not read.
    pid: u32,
    /// When the run started, in epoch milliseconds.
    started_at: i64,
    /// Whether the file held the object rust-run writes.
    readable: bool,
}

/// Reacts to a `lock_reaped` event: records the task dead and removes its lock.
///
/// # Errors
///
/// Returns the failure a dead record or its worktree commit gives.
///
/// Implements: rust-run/reaped-lock
/// Implements: rust-run/task-output-files
pub(crate) fn react(reaction: &Reaction<'_>) -> Result<(), FeatureError> {
    let Event::LockReaped(reaped) = &reaction.envelope.event else {
        return Ok(());
    };
    let folder = reaction.change;
    let path = lock_path(folder, &reaped.task);
    let Some(locked) = read_lock(&path) else {
        return Ok(());
    };
    if !lock_matches(&locked, reaped) {
        return Ok(());
    }
    if let Some(ending) = ended::ending(folder, &reaped.task) {
        let outcome = recover_ended(reaction, folder, &reaped.task, ending);
        scope::remove_output(folder, &reaped.task);
        lock::release(folder, &reaped.task);
        return outcome;
    }
    record(reaction, folder, reaped)?;
    scope::remove_output(folder, &reaped.task);
    lock::release(folder, &reaped.task);
    Ok(())
}

/// Finishes an ended task's record in the tree that holds its change.
fn recover_ended(
    reaction: &Reaction<'_>,
    folder: &Path,
    task: &str,
    ending: ended::Ending,
) -> Result<(), FeatureError> {
    let config = load_config(reaction.root).map_err(|error| failed(error.to_string()))?;
    let tree = tree_root(folder);
    let commits = worktree::is_worktree(reaction.root, &tree);
    let entry = ChangeEntry {
        folder: folder_name(folder),
        location: Location::Active,
        path: folder.to_path_buf(),
    };
    ended::finish(&tree, &entry, task, &config, commits, ending)
}

/// Records the death and commits it in a worktree, keeping the lock on failure.
fn record(
    reaction: &Reaction<'_>,
    folder: &Path,
    reaped: &LockReapedData,
) -> Result<(), FeatureError> {
    let config = load_config(reaction.root).map_err(|error| failed(error.to_string()))?;
    let tree = tree_root(folder);
    let commits = worktree::is_worktree(reaction.root, &tree);
    let death = dead::Death {
        root: &tree,
        config: &config,
        commits,
    };
    let name = folder_name(folder);
    let marker = marker(reaped, &reaction.envelope.timestamp);
    let error = dead::kill::<()>(folder, &name, &reaped.task, reaped.reason, &marker, &death)
        .expect_err("a recorded death always gives its ending");
    if expected_death(&error, &reaped.task, &name, reaped.reason) {
        Ok(())
    } else {
        Err(error)
    }
}

/// Gives whether a lock reads as the pid and start time an event names.
fn lock_matches(locked: &Locked, reaped: &LockReapedData) -> bool {
    if !locked.readable {
        return reaped.pid == 0;
    }
    locked.pid == reaped.pid && locked.started_at == reaped.started_at
}

/// The `.run/running/<task>.pid` path of one task.
fn lock_path(folder: &Path, task: &str) -> PathBuf {
    folder
        .join(".run")
        .join("running")
        .join(format!("{task}.pid"))
}

/// Reads one lock, or gives none when the file is missing or cannot be read.
fn read_lock(path: &Path) -> Option<Locked> {
    let text = fs::read_to_string(path).ok()?;
    Some(parse_lock(&text).map_or(
        Locked {
            pid: 0,
            started_at: 0,
            readable: false,
        },
        |(pid, started_at)| Locked {
            pid,
            started_at,
            readable: true,
        },
    ))
}

/// Reads the object rust-run writes into a lock, or none for other text.
fn parse_lock(text: &str) -> Option<(u32, i64)> {
    let inner = text.trim().strip_prefix('{')?.strip_suffix('}')?;
    let mut pid = None;
    let mut started_at = None;
    for field in inner.split(',') {
        let (key, value) = field.split_once(':')?;
        match key.trim() {
            "\"pid\"" => pid = Some(value.trim().parse::<u32>().ok()?),
            "\"startedAt\"" => started_at = Some(value.trim().parse::<i64>().ok()?),
            _ => {}
        }
    }
    Some((pid?, started_at?))
}

/// TypeScript's reaped marker for a lock event.
fn marker(reaped: &LockReapedData, timestamp: &str) -> String {
    let reason = reaped.reason.as_str();
    format!(
        "---\nreason: {reason}\npid: {}\nstarted_at: {}\nreaped_at: {timestamp}\n---\nTask execution terminated by watcher reaper ({reason}).\n",
        reaped.pid,
        time::format_utc(reaped.started_at),
    )
}

/// Whether the error is the ending a recorded death gives, not a commit failure.
fn expected_death(error: &FeatureError, task: &str, name: &str, reason: DeadReason) -> bool {
    let FeatureError::Failed { message, .. } = error else {
        return false;
    };
    *message == text::died(task, name, reason.as_str())
}

/// The root of the tree that holds the change folder.
fn tree_root(folder: &Path) -> PathBuf {
    folder.ancestors().nth(3).unwrap_or(folder).to_path_buf()
}

/// The change folder's name.
fn folder_name(folder: &Path) -> String {
    folder
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// Builds the failed error for a config the reaction cannot read.
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
