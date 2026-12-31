//! Catching a worktree change up after a `commit_failed` halt.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{
    DeadReason, Event, FailureReason, RegressionReason, RetryData, parse_event_line,
};
use osq_kernel_config::Config;
use osq_kernel_specs::parse_frontmatter;
use osq_kernel_storage::{ChangeEntry, ChangeState, EventStream, StateRecord};
use osq_kernel_vcs::{GitVcs, Vcs};

use super::{commit, events, halt, scope, text};

/// The target and reason a caught-up halt clears.
const CHANGE: &str = "change";

/// The reason text rust-retry gives a marker without one.
const REGRESSED: &str = "regressed";

/// Commits a halted change's pending dead tasks and clears a `commit_failed`
/// halt within `gates.commitRetries`.
///
/// # Errors
///
/// Returns a `Failed` error with the command `run` when another halt or a spent
/// budget refuses the change, and when committing a pending dead task fails.
///
/// Implements: rust-run/commit-catch-up
pub(crate) fn run(root: &Path, entry: &ChangeEntry, config: &Config) -> Result<(), FeatureError> {
    let state = ChangeState::at(&entry.path);
    let record = StateRecord::Regressed(CHANGE);
    if !state.has(record) {
        return Ok(());
    }
    let marker = entry.path.join(record.path());
    let content = state
        .read(record)
        .ok_or_else(|| failed_text(format!("cannot read {}", marker.display())))?;
    let reason = marker_reason(&content);
    if reason != RegressionReason::CommitFailed.as_str() {
        return Err(failed_text(refusal(&entry.folder, &reason)));
    }
    if commit_failed_count(&entry.path) > config.gates.commit_retries {
        return Err(failed_text(refusal(&entry.folder, &reason)));
    }
    commit_pending(root, entry, config)?;
    clear(entry)
}

/// Commits each pending dead task with its marker's reason, keeping its patch.
///
/// # Errors
///
/// Returns a `Failed` error after recording a new `commit_failed` halt when a
/// dead commit fails.
///
/// Implements: rust-run/commit-catch-up
fn commit_pending(root: &Path, entry: &ChangeEntry, config: &Config) -> Result<(), FeatureError> {
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let status = vcs
        .status()
        .map_err(|error| failed_text(error.to_string()))?;
    let change = scope::relative(root, &entry.path);
    for task in pending_dead(&status, &change) {
        let reason = dead_reason(&entry.path, &task);
        if let Err(error) = commit::dead_with(root, &entry.path, &task, &reason, config, true) {
            halt::record(&entry.path, RegressionReason::CommitFailed, &error, config)?;
            return Err(failed_text(text::commit_failed_dead(
                &task,
                &entry.folder,
                &reason,
                error,
            )));
        }
    }
    Ok(())
}

/// Renames the active halt marker and appends the automatic `retry` event.
///
/// # Errors
///
/// Returns a `Failed` error when the marker cannot be renamed or the event
/// cannot be written.
///
/// Implements: rust-run/commit-catch-up
fn clear(entry: &ChangeEntry) -> Result<(), FeatureError> {
    let state = ChangeState::at(&entry.path);
    let ordinal = state
        .last_kept(StateRecord::Dead(CHANGE))
        .max(state.last_kept(StateRecord::Regressed(CHANGE)))
        + 1;
    let event = Event::Retry(RetryData {
        target: CHANGE.to_owned(),
        reason: FailureReason::CommitFailed,
        attempt: ordinal + 1,
        automatic: Some(true),
    });
    let record = StateRecord::Regressed(CHANGE);
    state
        .keep(
            &[record],
            ordinal,
            EventStream::Change,
            &events::envelope(event),
        )
        .map_err(|error| {
            failed_text(format!(
                "cannot keep {}: {error}",
                entry.path.join(record.path()).display()
            ))
        })?;
    Ok(())
}

/// The frontmatter reason of a halt marker, or rust-retry's fallback.
///
/// Implements: rust-run/commit-catch-up
fn marker_reason(content: &str) -> String {
    frontmatter_text(content, "reason")
        .map(|reason| reason.trim().to_owned())
        .filter(|reason| !reason.is_empty())
        .unwrap_or_else(|| REGRESSED.to_owned())
}

/// A dead marker's reason, or `no_result` without one.
///
/// Implements: rust-run/commit-catch-up
/// Implements: rust-run/ended-task-recovery
pub(crate) fn dead_reason(folder: &Path, task: &str) -> String {
    let content = ChangeState::at(folder)
        .read(StateRecord::Dead(task))
        .unwrap_or_default();
    frontmatter_text(&content, "reason")
        .map(|reason| reason.trim().to_owned())
        .filter(|reason| !reason.is_empty())
        .unwrap_or_else(|| DeadReason::NoResult.as_str().to_owned())
}

/// A string frontmatter field, or none without one that parses.
///
/// Implements: rust-run/commit-catch-up
fn frontmatter_text(content: &str, key: &str) -> Option<String> {
    let frontmatter = parse_frontmatter(content).ok()?;
    frontmatter
        .data
        .iter()
        .find(|(name, _)| name.as_str() == Some(key))
        .and_then(|(_, value)| value.as_str())
        .map(str::to_owned)
}

/// How many `commit_failed` regressed events follow the last human retry.
///
/// Implements: rust-run/commit-catch-up
fn commit_failed_count(folder: &Path) -> u64 {
    let Some(content) = ChangeState::at(folder).events(EventStream::Change) else {
        return 0;
    };
    let mut count = 0;
    for line in content.lines() {
        let Ok(envelope) = parse_event_line(line.trim()) else {
            continue;
        };
        match envelope.event {
            Event::Retry(data) if data.target == CHANGE && data.automatic.is_none() => count = 0,
            Event::Regressed(data) if data.reason == Some(RegressionReason::CommitFailed) => {
                count += 1;
            }
            _ => {}
        }
    }
    count
}

/// The pending dead marker tasks status lists as untracked or added.
///
/// Implements: rust-run/commit-catch-up
fn pending_dead(status: &[osq_kernel_vcs::StatusEntry], change: &str) -> Vec<String> {
    scope::pending(status, change, |record| match record {
        StateRecord::Dead(task) => Some(task),
        _ => None,
    })
}

/// The refusal for a halt the catch-up may not clear.
///
/// Implements: rust-run/commit-catch-up
fn refusal(folder: &str, reason: &str) -> String {
    let digits: String = folder.chars().take_while(char::is_ascii_digit).collect();
    let id = if digits.is_empty() { folder } else { &digits };
    format!("Change {folder} is halted ({reason}); run osq retry {id} change")
}

/// Builds the failed error for a catch-up that could not be made.
///
/// Implements: rust-run/commit-catch-up
fn failed_text(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
