//! Finishing a task an earlier run started, from its output files.

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{Event, parse_event_line};
use osq_kernel_config::Config;
use osq_kernel_harnesses::ProcessFiles;
use osq_kernel_specs::read_task_file;
use osq_kernel_storage::ChangeEntry;

use super::run::{self as run_parts, RunError};
use super::{dead, ended, scope, start, text};

/// Everything an adopting run needs while its task's lock is held.
pub(crate) struct Adopt<'a> {
    /// The root of the tree the change lives in.
    pub(crate) root: &'a Path,
    /// The change folder.
    pub(crate) entry: &'a ChangeEntry,
    /// The task number.
    pub(crate) task: &'a str,
    /// The config with the executor and the limits.
    pub(crate) config: &'a Config,
    /// Whether the change lives in a worktree rather than the checkout.
    pub(crate) commits: bool,
    /// The start time of the lock this run took over.
    pub(crate) started_at: i64,
}

/// Finishes the task an earlier run started instead of starting it again.
///
/// # Errors
///
/// Returns a `Failed` error for an approval conflict, a missing before
/// snapshot, a start failure, a scope violation and every death the verdict
/// records.
///
/// Implements: rust-run/task-adoption
pub(crate) fn run(adopt: &Adopt<'_>) -> Result<String, RunError> {
    let Adopt {
        root,
        entry,
        task,
        config,
        commits,
        started_at,
    } = *adopt;
    if let Some(ending) = ended::ending(&entry.path, task) {
        if let Err(error) = ended::finish(root, entry, task, config, commits, ending) {
            return Err(RunError::keeping(entry, task, error));
        }
        return match ending {
            ended::Ending::Done => Ok(text::done(task, &entry.folder)),
            ended::Ending::Dead(reason) => {
                Err(failed(text::died(task, &entry.folder, reason.as_str())).into())
            }
        };
    }
    let death = dead::Death {
        root,
        config,
        commits,
    };
    run_parts::check_approval(entry, task, &death)?;
    let before = scope::read_before(&entry.path, task).ok_or_else(|| {
        failed(format!(
            "task {task} of {} cannot be adopted: .run/output/{task}.before.json does not read",
            entry.folder
        ))
    })?;
    let task_file = read_task_file(&entry.path.join("tasks").join(format!("{task}.md")))
        .map_err(|error| failed(error.to_string()))?;
    let started = if exited_after_started(&entry.path, task) {
        start::Started {
            started_ms: started_at,
            exit: Some(start::Exit {
                code: file_exit(&entry.path, task),
                timed_out: false,
                stalled: false,
            }),
        }
    } else {
        let start = start::Start {
            root,
            folder: &entry.path,
            name: &entry.folder,
            task,
            config,
            commits,
            attempt: 1,
            prompt: "",
        };
        let request = start::request(&start, true)?;
        let mut started = start::drive(&start, &request)?;
        started.started_ms = started_at;
        started
    };
    run_parts::finish(run_parts::Finish {
        root,
        entry,
        task,
        config,
        commits,
        task_file: &task_file,
        death: &death,
        before: &before,
        started,
    })
}

/// Whether the task's events already hold an `exited` line after a `started`.
///
/// Implements: rust-run/task-adoption
fn exited_after_started(folder: &Path, task: &str) -> bool {
    let path = folder
        .join(".run")
        .join("events")
        .join(format!("{task}.jsonl"));
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    let mut started = false;
    let mut exited = false;
    for line in text.lines() {
        match parse_event_line(line).map(|envelope| envelope.event) {
            Ok(Event::Started(_)) => {
                started = true;
                exited = false;
            }
            Ok(Event::Exited(_)) => exited = started,
            _ => {}
        }
    }
    exited
}

/// Reads the exit code an ended harness wrote, or 1 when it wrote none.
///
/// Implements: rust-run/task-adoption
fn file_exit(folder: &Path, task: &str) -> i32 {
    let files = ProcessFiles::at(&scope::output_stem(folder, task));
    let text = fs::read_to_string(files.exit).ok();
    text.and_then(|text| {
        text.strip_suffix('\n')
            .and_then(|line| line.trim().parse().ok())
    })
    .unwrap_or(1)
}

/// Builds the failed error for an adoption step.
///
/// Implements: rust-run/task-adoption
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
