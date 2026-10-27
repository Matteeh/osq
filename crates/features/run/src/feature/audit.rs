//! The done-task scope audit a run makes before it spawns an executor.
//!
//! It labels every changed path of every stale done task with its writer, runs
//! the task's verify, and either recertifies the task or records its
//! regression. TypeScript's watcher audit and `autoRecertify` decide the same.

mod event;
mod facts;
mod json;
mod label;
mod marker;

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_config::Config;
use osq_kernel_specs::read_task_file;
use osq_kernel_storage::{
    ChangeEntry, DoneScope, differing_scope_paths, read_done_scope, refresh_done_marker,
    task_scope_hash,
};

use super::{events, output, text, time, verdict};

/// One done task and the facts its marker and task file give.
struct DoneTask {
    /// The task id, as the marker's file name.
    id: String,
    /// The id as a number, for the numeric order and later-task test.
    number: u64,
    /// The task file's verify command.
    verify: String,
    /// The task file's scope entries.
    scope: Vec<String>,
    /// The scope the done marker recorded.
    recorded: DoneScope,
}

/// Checks every done task and recertifies or regresses each stale one.
///
/// # Errors
///
/// Returns a `Failed` error when a verify cannot start, a marker cannot be
/// refreshed or written, an event cannot be appended, git cannot be read, or a
/// task's scope regressed.
///
/// Implements: rust-run/done-task-audit
pub(crate) fn run(
    root: &Path,
    entry: &ChangeEntry,
    config: &Config,
    commits: bool,
) -> Result<(), FeatureError> {
    let done = done_tasks(entry);
    for task in &done {
        if regressed(entry, &task.id).exists() {
            return Err(failed(text::regressed(&task.id, &entry.folder)));
        }
        let current = task_scope_hash(root, &task.scope);
        if current.hash == task.recorded.scope_hash {
            continue;
        }
        audit_task(root, entry, config, commits, &done, task, &current)?;
    }
    Ok(())
}

/// Audits one stale done task: labels its paths, verifies it, then records.
fn audit_task(
    root: &Path,
    entry: &ChangeEntry,
    config: &Config,
    commits: bool,
    done: &[DoneTask],
    task: &DoneTask,
    current: &osq_kernel_storage::ScopeHash,
) -> Result<(), FeatureError> {
    let differing = differing_scope_paths(&task.recorded.scope_files, current);
    let paths = label::paths(&differing);
    let manual = facts::manual_paths(root);
    let sync = facts::sync_paths(root, entry, config, commits, &paths)?;
    let later: Vec<label::Later<'_>> = done
        .iter()
        .filter(|other| matches!(other.number.cmp(&task.number), std::cmp::Ordering::Greater))
        .map(|other| label::Later {
            number: other.number,
            scope: &other.scope,
            files: &other.recorded.scope_files,
        })
        .collect();
    let attribution = label::attribute(&differing, &later, current, &manual, &sync);
    let (outcome, log) = verdict::verify(
        root,
        entry,
        config,
        &task.verify,
        config.timeouts.verify_timeout,
        verdict::VerifyStream::Task(&task.id),
        None,
    )?;
    let passed = !outcome.timed_out && outcome.exit_code == 0;
    if passed && attribution.iter().all(|item| item.attribution != "unknown") {
        recertify(
            entry,
            config,
            task,
            current,
            &differing,
            &attribution,
            &outcome,
        )?;
        return Ok(());
    }
    regress(
        entry,
        config,
        task,
        current,
        &differing,
        &attribution,
        &outcome,
        &log,
        passed,
    )?;
    Err(failed(text::regressed(&task.id, &entry.folder)))
}

/// Refreshes a recertified marker and appends its `recertification` event.
fn recertify(
    entry: &ChangeEntry,
    config: &Config,
    task: &DoneTask,
    current: &osq_kernel_storage::ScopeHash,
    differing: &[String],
    attribution: &[label::Attribution],
    outcome: &osq_kernel_harnesses::VerifyOutcome,
) -> Result<(), FeatureError> {
    let now = time::format_utc(time::now_ms());
    refresh_done_marker(
        &entry.path,
        &task.id,
        &task.recorded.scope_hash,
        current,
        &now,
    )
    .map_err(|error| failed(error.to_string()))?;
    let tail = output::tail_verify_output(
        &outcome.output,
        config.limits.marker_output_lines,
        config.limits.marker_line_chars,
    );
    let event = event::recertification(&event::Recertified {
        task: &task.id,
        differing,
        attribution,
        command: &task.verify,
        exit_code: i64::from(outcome.exit_code),
        output: &tail,
        timed_out: outcome.timed_out,
        recorded_hash: &task.recorded.scope_hash,
        current_hash: &current.hash,
    })?;
    events::append(&entry.path, &format!("{}.jsonl", task.id), event)
}

/// Writes a stale task's regression marker and appends its `regressed` event.
#[expect(
    clippy::too_many_arguments,
    reason = "the audit row names each fact once"
)]
fn regress(
    entry: &ChangeEntry,
    config: &Config,
    task: &DoneTask,
    current: &osq_kernel_storage::ScopeHash,
    differing: &[String],
    attribution: &[label::Attribution],
    outcome: &osq_kernel_harnesses::VerifyOutcome,
    log: &str,
    passed: bool,
) -> Result<(), FeatureError> {
    let duration = json::duration(outcome.duration);
    let resolver = marker::recorded_resolver(&entry.path, &task.id);
    marker::write(
        &entry.path,
        config,
        &marker::Stale {
            task: &task.id,
            differing,
            attribution,
            recorded_hash: &task.recorded.scope_hash,
            current_hash: &current.hash,
            command: &task.verify,
            exit_code: i64::from(outcome.exit_code),
            duration: &duration,
            timed_out: outcome.timed_out,
            verification_passed: passed,
            output: &outcome.output,
            log,
            recorded_resolver: resolver,
        },
    )?;
    let tail = output::tail_verify_output(
        &outcome.output,
        config.limits.marker_output_lines,
        config.limits.marker_line_chars,
    );
    let event = event::regressed(&event::Regressed {
        task: &task.id,
        differing,
        attribution,
        recorded_hash: &task.recorded.scope_hash,
        current_hash: &current.hash,
        command: &task.verify,
        exit_code: i64::from(outcome.exit_code),
        duration: &duration,
        timed_out: outcome.timed_out,
        verification_passed: passed,
        output: &tail,
        recorded_resolver: resolver,
    })?;
    events::append(&entry.path, &format!("{}.jsonl", task.id), event)
}

/// The marker's `.run/regressed/<task>.md` path.
fn regressed(entry: &ChangeEntry, task: &str) -> std::path::PathBuf {
    entry
        .path
        .join(".run")
        .join("regressed")
        .join(format!("{task}.md"))
}

/// Every done task whose marker and task file read, in numeric order.
fn done_tasks(entry: &ChangeEntry) -> Vec<DoneTask> {
    let dir = entry.path.join(".run").join("done");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut ids: Vec<(u64, String)> = entries
        .flatten()
        .filter_map(|item| item.file_name().into_string().ok())
        .filter_map(|id| id.parse::<u64>().ok().map(|number| (number, id)))
        .collect();
    ids.sort_by_key(|(number, _)| *number);
    ids.into_iter()
        .filter_map(|(number, id)| {
            let recorded = read_done_scope(&entry.path, &id)?;
            let task_file =
                read_task_file(&entry.path.join("tasks").join(format!("{id}.md"))).ok()?;
            Some(DoneTask {
                id,
                number,
                verify: task_file.verify,
                scope: task_file.scope,
                recorded,
            })
        })
        .collect()
}

/// Builds the failed error for an audit step.
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
