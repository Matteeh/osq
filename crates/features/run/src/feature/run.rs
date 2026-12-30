//! Running one task: the refusals, the lock, the approval check and the end.

#[path = "dependencies.rs"]
mod dependencies;
#[path = "manifests.rs"]
mod manifests;

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::DeadReason;
use osq_kernel_config::Config;
use osq_kernel_specs::{TaskFile, read_task_file};
use osq_kernel_storage::{ChangeEntry, change_folder_seal, read_retry_context};

use super::{
    adopt, audit, commit, dead, done, ended, format, lock, pre_spawn, refusals, scope, start, sync,
    text, verdict, worktree,
};
use crate::prompt::{PriorAttempt, executor_prompt};

/// Runs one task of an active change once.
///
/// # Errors
///
/// Returns a `Failed` error with the command `run` for every refusal the run
/// requirements name, for a lock another run holds, and for a task that dies.
///
/// Implements: rust-run/run-refusals
/// Implements: rust-run/run-lock
/// Implements: rust-run/run-approval-check
/// Implements: rust-run/dead-record
/// Implements: rust-run/worktree-run
/// Implements: rust-run/task-output-files
pub(crate) fn run_one(root: &Path, id: &str, task: &str) -> Result<String, FeatureError> {
    let (entry, config, tree_root) = refusals::check(root, id, task)?;
    let acquired = lock::acquire(&entry.path, task)?;
    let commits = worktree::is_worktree(root, &tree_root);
    let outcome = match acquired {
        lock::Acquired::Fresh => after_lock(&tree_root, &entry, task, &config, commits),
        lock::Acquired::Adopted(started_at) => adopt::run(&adopt::Adopt {
            root: &tree_root,
            entry: &entry,
            task,
            config: &config,
            commits,
            started_at,
        }),
        lock::Acquired::Busy => return Err(failed(text::already_running(task, &entry.folder))),
    };
    match outcome {
        Ok(output) => {
            scope::remove_output(&entry.path, task);
            lock::release(&entry.path, task);
            Ok(output)
        }
        Err(failure) => {
            if !failure.keeps() {
                scope::remove_output(&entry.path, task);
                lock::release(&entry.path, task);
            }
            Err(failure.into_error())
        }
    }
}

/// An error from a run while its lock is held, and whether the task stays.
pub(crate) struct RunError {
    /// The failure the run gives.
    error: FeatureError,
    /// Whether the lock and output files stay for a later run.
    keep: bool,
}

impl RunError {
    /// Wraps a failure that keeps the task when no marker forbids it.
    ///
    /// Implements: rust-run/run-lock
    pub(crate) fn keeping(entry: &ChangeEntry, task: &str, error: FeatureError) -> Self {
        let dead = matches!(
            ended::ending(&entry.path, task),
            Some(ended::Ending::Dead(_))
        );
        let regressed = entry
            .path
            .join(".run")
            .join("regressed")
            .join("change.md")
            .exists();
        Self {
            error,
            keep: !dead && !regressed,
        }
    }

    /// Whether the run keeps the lock and output files.
    fn keeps(&self) -> bool {
        self.keep
    }

    /// Unwraps the failure the caller gives.
    fn into_error(self) -> FeatureError {
        self.error
    }
}

impl From<FeatureError> for RunError {
    /// Keeps nothing, so each `?` before the harness exits stays as it is.
    fn from(error: FeatureError) -> Self {
        Self { error, keep: false }
    }
}

/// Wraps a `finish` failure, keeping the task only when the harness exited.
///
/// Implements: rust-run/run-lock
fn finish_error(entry: &ChangeEntry, task: &str, exited: bool, error: FeatureError) -> RunError {
    if exited {
        RunError::keeping(entry, task, error)
    } else {
        RunError::from(error)
    }
}

/// Runs everything that happens while the task's lock is held.
///
/// # Errors
///
/// Returns a `Failed` error for an approval conflict, a start failure, a scope
/// violation and every death the verdict records.
///
/// Implements: rust-run/executor-start
/// Implements: rust-run/done-task-audit
/// Implements: rust-run/run-scope-audit
/// Implements: rust-run/run-verdict
/// Implements: rust-run/done-record
/// Implements: rust-run/verified-task-commit
/// Implements: rust-run/run-sync
/// Implements: rust-run/task-output-files
fn after_lock(
    root: &Path,
    entry: &ChangeEntry,
    task: &str,
    config: &Config,
    commits: bool,
) -> Result<String, RunError> {
    let death = dead::Death {
        root,
        config,
        commits,
    };
    check_approval(entry, task, &death)?;
    let context = read_retry_context(&entry.path, task);
    if commits {
        sync::run(root, entry, config, context.attempt)?;
    }
    audit::run(root, entry, config, commits)?;
    let task_file = read_task_file(&entry.path.join("tasks").join(format!("{task}.md")))
        .map_err(|error| failed(error.to_string()))?;
    if context.attempt == 1 {
        pre_spawn::run(root, entry, task, &task_file, config, &death)?;
    }
    let prior = PriorAttempt {
        attempt: u32::try_from(context.attempt).unwrap_or(u32::MAX),
        reason: context.reason,
        output: context.output,
    };
    let prompt = executor_prompt(root, &entry.path, task, &prior)
        .map_err(|error| failed(error.to_string()))?;
    let started = start::run(&start::Start {
        root,
        folder: &entry.path,
        name: &entry.folder,
        task,
        config,
        commits,
        attempt: context.attempt,
        prompt: &prompt,
    })?;
    let before = scope::read_before(&entry.path, task)
        .ok_or_else(|| failed(format!(".run/output/{task}.before.json does not read")))?;
    finish(Finish {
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

/// Everything a run does after pi exits.
pub(crate) struct Finish<'a> {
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
    /// The task's parsed file.
    pub(crate) task_file: &'a TaskFile,
    /// What a death needs to be recorded.
    pub(crate) death: &'a dead::Death<'a>,
    /// The before snapshot read back from its output file.
    pub(crate) before: &'a scope::Snapshot,
    /// The start's ending.
    pub(crate) started: start::Started,
}

/// Audits, verifies and records a task after its pi exited.
///
/// # Errors
///
/// Returns a `Failed` error for a death, a scope violation, a denied dependency,
/// a failed verify and a commit git refused.
///
/// Implements: rust-run/executor-start
/// Implements: rust-run/run-scope-audit
/// Implements: rust-run/format-step
/// Implements: rust-run/dependency-gate
/// Implements: rust-run/run-verdict
/// Implements: rust-run/done-record
/// Implements: rust-run/verified-task-commit
/// Implements: rust-run/task-output-files
pub(crate) fn finish(finish: Finish<'_>) -> Result<String, RunError> {
    let exited = finish.started.exit.is_some();
    let entry = finish.entry;
    let task = finish.task;
    finish_after_start(finish).map_err(|error| finish_error(entry, task, exited, error))
}

/// Runs the steps a finished task takes after its start, without the keep decision.
///
/// # Errors
///
/// Returns a `Failed` error for a death, a scope violation, a denied dependency,
/// a failed verify and a commit git refused.
fn finish_after_start(finish: Finish<'_>) -> Result<String, FeatureError> {
    let Finish {
        root,
        entry,
        task,
        config,
        commits,
        task_file,
        death,
        before,
        started,
    } = finish;
    let after = scope::snapshot(root, &config.timeouts)?;
    let wrote_result = result_written(entry, task, started.started_ms);
    if let Some(exit) = started.exit {
        if exit.timed_out || exit.code != 0 {
            if !wrote_result {
                let reason = if exit.timed_out {
                    DeadReason::Timeout
                } else {
                    DeadReason::Crashed
                };
                let marker = if exit.stalled {
                    stall_marker(config)
                } else {
                    format!(
                        "---\nreason: {}\n---\nTask execution ended abnormally (exit code {}).\n",
                        reason.as_str(),
                        exit.code
                    )
                };
                return dead::kill(&entry.path, &entry.folder, task, reason, &marker, death);
            }
            start::exit_continued(&entry.path, task, exit.code)?;
        }
    } else if !wrote_result {
        return Err(failed(text::cannot_start(task, &entry.folder)));
    }
    let changes = scope::changed(before, &after);
    let format_files = format::files(root, task_file, &changes);
    scope::audit(root, entry, task, task_file, changes, death)?;
    format::run(root, entry, task, config, &format_files)?;
    dependencies::check(root, entry, task, task_file, config, death)?;
    verdict::judge(root, entry, task, task_file, config, death)?;
    done::record(root, entry, task, task_file)?;
    if commits {
        commit::verified(root, entry, task, task_file, config)?;
    }
    Ok(text::done(task, &entry.folder))
}

/// Builds the dead marker for a task whose harness wrote no output for the stall.
fn stall_marker(config: &Config) -> String {
    format!(
        "---\nreason: timeout\n---\nTask stalled: no output for {} seconds; osq stopped its process group.\n",
        config.timeouts.task_stall.as_secs()
    )
}

/// Whether the result file was written at or after the start, within one second.
fn result_written(entry: &ChangeEntry, task: &str, started_ms: i64) -> bool {
    let path = entry
        .path
        .join(".run")
        .join("results")
        .join(format!("{task}.md"));
    let Ok(modified) = fs::metadata(path).and_then(|metadata| metadata.modified()) else {
        return false;
    };
    let Ok(elapsed) = modified.duration_since(std::time::UNIX_EPOCH) else {
        return false;
    };
    i64::try_from(elapsed.as_millis()).is_ok_and(|millis| millis >= started_ms.saturating_sub(1000))
}

/// Compares the trimmed approval marker with the change folder's seal.
///
/// # Errors
///
/// Returns a `Failed` error after recording a `spec_conflict` death when the
/// marker is missing or names another seal, and when the folder cannot be
/// sealed.
///
/// Implements: rust-run/run-approval-check
/// Implements: rust-run/dead-record
pub(crate) fn check_approval(
    entry: &ChangeEntry,
    task: &str,
    death: &dead::Death<'_>,
) -> Result<(), FeatureError> {
    let path = entry.path.join(".run").join("approved");
    let approved = fs::read_to_string(&path)
        .ok()
        .map(|text| text.trim().to_owned());
    let Some(approved) = approved else {
        return die(entry, task, &text::missing_approval(), death);
    };
    let computed = change_folder_seal(&entry.path).map_err(|error| failed(error.to_string()))?;
    let current = computed.as_str();
    if approved == current {
        return Ok(());
    }
    die(
        entry,
        task,
        &text::changed_approval(&approved, current),
        death,
    )
}

/// Records a `spec_conflict` death and returns the failed ending.
fn die(
    entry: &ChangeEntry,
    task: &str,
    marker: &str,
    death: &dead::Death<'_>,
) -> Result<(), FeatureError> {
    dead::kill(
        &entry.path,
        &entry.folder,
        task,
        DeadReason::SpecConflict,
        marker,
        death,
    )
}

/// Builds the failed error for a run step.
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
