//! The `plan <id> --run [--worker]` command: checks, then one headless planner.

mod checks;
mod planner;
mod prepare;
mod record;
mod scratch;
mod start;
mod time;

use std::fs;
use std::path::Path;
use std::time::Instant;

use osq_core::FeatureError;
use osq_core::event::{AutoSteerOutcome, PlanRunOutcome};

use self::checks::Accepted;

pub(crate) use start::run as start;

/// Runs `plan <id> --run`, with `--worker` running the planner in this process.
///
/// # Errors
///
/// Returns a `Failed` error for command `plan` only when one of "Plan run
/// checks" refuses the run.
///
/// Implements: rust-plan/plan-run-checks
/// Implements: rust-plan/plan-run-worker
pub(crate) fn run_plan(
    root: &Path,
    id: &str,
    notes: Option<&str>,
    now_ms: i64,
) -> Result<String, FeatureError> {
    let accepted = checks::checks(root, id)?;
    let started = Instant::now();
    record::write_running(&accepted.folder, now_ms)?;
    let worked = worker(&accepted, notes, now_ms);
    let outcome = outcome(&worked);
    record::append_plan_ran(
        &accepted.folder,
        outcome,
        accepted.config.planner.model.clone(),
        started.elapsed().as_secs(),
        worked.exit_code,
        &worked.changed,
        worked.error.clone(),
    )?;
    match outcome {
        PlanRunOutcome::Planned => {}
        PlanRunOutcome::Unchanged => {
            finished(&accepted, now_ms, &worked, AutoSteerOutcome::Unchanged)?;
        }
        PlanRunOutcome::Failed => {
            finished(&accepted, now_ms, &worked, AutoSteerOutcome::Failed)?;
        }
        PlanRunOutcome::TimedOut => {
            finished(&accepted, now_ms, &worked, AutoSteerOutcome::TimedOut)?;
        }
    }
    Ok(format!(
        "Planner for {}: {}\n",
        accepted.name,
        outcome.as_str()
    ))
}

/// What one worker run did.
struct Worked {
    /// Change-folder-relative paths the planner added, changed or removed.
    changed: Vec<String>,
    /// The planner's exit code, absent when it never exited.
    exit_code: Option<i32>,
    /// Whether the planner hit its timeout.
    timed_out: bool,
    /// Whether the planner paused on a usage limit.
    paused: bool,
    /// The failure text, absent when the run reported none.
    error: Option<String>,
}

/// Runs the planner in its scratch tree and copies the plan files back.
///
/// Implements: rust-plan/plan-run-worker
fn worker(accepted: &Accepted, notes: Option<&str>, now_ms: i64) -> Worked {
    let mut worked = Worked {
        changed: Vec::new(),
        exit_code: None,
        timed_out: false,
        paused: false,
        error: None,
    };
    let scratch = match scratch::make(
        &accepted.config,
        &accepted.repo_root,
        &accepted.folder,
        &accepted.name,
    ) {
        Ok(scratch) => scratch,
        Err(error) => return retry(worked, error),
    };
    plan_in(
        &accepted.folder,
        &accepted.name,
        &scratch,
        notes,
        now_ms,
        &mut worked,
        accepted,
    );
    scratch::remove(&accepted.config, &accepted.repo_root, &scratch);
    worked
}

/// Runs one planner in `scratch`, recording what happened in `worked`.
///
/// Implements: rust-plan/plan-run-worker
fn plan_in(
    folder: &Path,
    name: &str,
    scratch: &Path,
    notes: Option<&str>,
    now_ms: i64,
    worked: &mut Worked,
    accepted: &Accepted,
) {
    if let Some(command) = accepted.config.vcs.prepare.as_deref()
        && let Err(error) = prepare::run(scratch, command, &accepted.config.timeouts)
    {
        worked.error = Some(error);
        return;
    }
    let prompt = match prompt(folder, notes) {
        Ok(prompt) => prompt,
        Err(error) => {
            worked.error = Some(error);
            return;
        }
    };
    match planner::run(&accepted.config, folder, scratch, &prompt, now_ms) {
        Ok(ran) => {
            worked.exit_code = ran.exit_code;
            worked.timed_out = ran.timed_out;
            worked.paused = ran.paused;
            worked.error = ran.error;
        }
        Err(error) => worked.error = Some(error),
    }
    let scratch_change = scratch.join("openspec").join("changes").join(name);
    match scratch::copy_back(folder, &scratch_change) {
        Ok(changed) => worked.changed = changed,
        Err(error) => worked.error = Some(error),
    }
}

/// Writes the finished record, unless the outcome leaves the running one.
///
/// # Errors
///
/// Returns the storage error as a `Failed` error for command `plan`.
///
/// Implements: rust-plan/plan-run-worker
fn finished(
    accepted: &Accepted,
    now_ms: i64,
    worked: &Worked,
    outcome: AutoSteerOutcome,
) -> Result<(), FeatureError> {
    record::write_finished(
        &accepted.folder,
        outcome,
        &worked.changed,
        now_ms,
        worked.error.clone(),
    )
}

/// The outcome "Worker outcomes" decides from what the run did.
///
/// Implements: rust-plan/plan-run-worker
fn outcome(worked: &Worked) -> PlanRunOutcome {
    if worked.timed_out {
        return PlanRunOutcome::TimedOut;
    }
    if worked.paused || worked.failed() {
        return PlanRunOutcome::Failed;
    }
    if worked.changed.is_empty() {
        return PlanRunOutcome::Unchanged;
    }
    PlanRunOutcome::Planned
}

impl Worked {
    /// Whether the run failed before or while it planned.
    ///
    /// Implements: rust-plan/plan-run-worker
    fn failed(&self) -> bool {
        if self.error.is_some() {
            return true;
        }
        self.exit_code.is_some_and(|code| code != 0)
    }
}

/// Marks one run failed with a message.
///
/// Implements: rust-plan/plan-run-worker
fn retry(mut worked: Worked, error: String) -> Worked {
    worked.error = Some(error);
    worked
}

/// Reads the plan prompt, adding the human's notes when given.
///
/// Implements: rust-plan/plan-run-worker
fn prompt(folder: &Path, notes: Option<&str>) -> Result<String, String> {
    let path = folder.join("plan-prompt.md");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    match notes {
        Some(notes) => Ok(format!("{text}\n\n## Notes from the human\n\n{notes}")),
        None => Ok(text),
    }
}
