//! Finishing the record of a task that ended before its run finished.

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{DeadReason, Event, parse_event_line};
use osq_kernel_config::Config;
use osq_kernel_specs::read_task_file;
use osq_kernel_storage::ChangeEntry;
use osq_kernel_vcs::{GitVcs, Vcs};

use super::{catch_up, commit, dead, done, events, scope};

/// The ending a task's marker names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    /// The task's done marker exists.
    Done,
    /// The task's dead marker exists with this reason.
    Dead(DeadReason),
}

/// Which ending the task's done or dead marker names, if one exists.
///
/// Implements: rust-run/ended-task-recovery
pub(crate) fn ending(folder: &Path, task: &str) -> Option<Ending> {
    let run = folder.join(".run");
    if run.join("done").join(task).exists() {
        return Some(Ending::Done);
    }
    if run.join("dead").join(format!("{task}.md")).exists() {
        return Some(Ending::Dead(dead_reason(folder, task)));
    }
    None
}

/// Writes what an ended task's record still lacks and nothing else.
///
/// # Errors
///
/// Returns a `Failed` error when an event, a checkbox or a worktree commit
/// cannot be written; a refused commit also halts the change.
///
/// Implements: rust-run/ended-task-recovery
pub(crate) fn finish(
    root: &Path,
    entry: &ChangeEntry,
    task: &str,
    config: &Config,
    commits: bool,
    ending: Ending,
) -> Result<(), FeatureError> {
    match ending {
        Ending::Done => {
            if !has_ending_event(&entry.path, task, |event| matches!(event, Event::Done(_))) {
                events::done(&entry.path, task)?;
            }
            done::tick(&entry.path, task)?;
        }
        Ending::Dead(reason) => {
            if !has_ending_event(&entry.path, task, |event| matches!(event, Event::Dead(_))) {
                dead::append_event(&entry.path, task, reason)?;
            }
        }
    }
    if commits {
        commit_missing(root, entry, task, config, ending)?;
    }
    Ok(())
}

/// Commits the task's record when git status still lists its marker.
///
/// # Errors
///
/// Returns a `Failed` error when git status, the task file or the commit fails.
fn commit_missing(
    root: &Path,
    entry: &ChangeEntry,
    task: &str,
    config: &Config,
    ending: Ending,
) -> Result<(), FeatureError> {
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let status = vcs.status().map_err(|error| failed(error.to_string()))?;
    let change = scope::relative(root, &entry.path);
    let marker = match ending {
        Ending::Done => format!("{change}/.run/done/{task}"),
        Ending::Dead(_) => format!("{change}/.run/dead/{task}.md"),
    };
    if !status.iter().any(|entry| entry.path == marker) {
        return Ok(());
    }
    match ending {
        Ending::Done => {
            let path = entry.path.join("tasks").join(format!("{task}.md"));
            let task_file = read_task_file(&path).map_err(|error| failed(error.to_string()))?;
            commit::verified(root, entry, task, &task_file, config)
        }
        Ending::Dead(reason) => {
            let death = dead::Death {
                root,
                config,
                commits: true,
            };
            dead::commit_records(&death, &entry.path, &entry.folder, task, reason, true)
        }
    }
}

/// Whether the task's event stream holds a matching event after its last
/// `started` line.
fn has_ending_event(folder: &Path, task: &str, matches: impl Fn(&Event) -> bool) -> bool {
    let path = folder
        .join(".run")
        .join("events")
        .join(format!("{task}.jsonl"));
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    let parsed: Vec<Event> = text
        .lines()
        .filter_map(|line| parse_event_line(line.trim()).ok())
        .map(|envelope| envelope.event)
        .collect();
    let last_started = parsed
        .iter()
        .rposition(|event| matches!(event, Event::Started(_)));
    let tail = last_started.map_or(&parsed[..], |index| &parsed[index..]);
    tail.iter().any(matches)
}

/// The dead reason a marker's frontmatter names, or `no_result`.
fn dead_reason(folder: &Path, task: &str) -> DeadReason {
    let name = catch_up::dead_reason(folder, task);
    DeadReason::ALL
        .into_iter()
        .find(|reason| reason.as_str() == name)
        .unwrap_or(DeadReason::NoResult)
}

/// Builds the failed error for a recovery step.
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
