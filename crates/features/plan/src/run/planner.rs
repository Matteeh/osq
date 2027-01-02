//! Starting the planner once in the scratch tree.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use osq_kernel_config::Config;
use osq_kernel_harnesses::named_harness;
use osq_kernel_runners::{
    Harness, Role, RoleSettings, RunOutcome, RunnerSettings, SystemClock, TaskRequest, run_task,
};

use super::record;
use super::time::now_ms;

/// TypeScript's default `gates.usageLimitWaitSeconds`.
const USAGE_LIMIT_WAIT: Duration = Duration::from_mins(30);

/// How one planner start ended.
pub(crate) struct Ran {
    /// The planner's exit code, absent when it never exited.
    pub(crate) exit_code: Option<i32>,
    /// Whether the planner hit its timeout.
    pub(crate) timed_out: bool,
    /// Whether the planner paused on a usage limit.
    pub(crate) paused: bool,
    /// The failure text, absent when the run reported none.
    pub(crate) error: Option<String>,
}

/// Starts the planner once in `scratch_root`, appending each event as it comes.
///
/// # Errors
///
/// Returns a message when the events cannot be appended.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn run(
    config: &Config,
    folder: &Path,
    scratch_root: &Path,
    prompt: &str,
) -> Result<Ran, String> {
    let source_env: BTreeMap<String, String> = std::env::vars().collect();
    let settings = runner_settings(config);
    let mut harnesses: BTreeMap<String, Box<dyn Harness>> = BTreeMap::new();
    let mut planning = config.clone();
    if let Some(agent) = &config.planner.agent {
        planning.opencode.agent.clone_from(agent);
    }
    if let Some(harness) = named_harness(config.planner.harness, &planning, &source_env) {
        harnesses.insert(config.planner.harness.as_str().to_owned(), harness);
    }
    let request = TaskRequest {
        role: Role::Planner,
        task: String::from("planner"),
        prompt: prompt.to_owned(),
        cwd: scratch_root.to_path_buf(),
        source_env,
        extra_env: BTreeMap::new(),
        record: None,
        output: None,
        adopt: false,
    };
    let mut kept = Ok(());
    let outcome = run_task(
        &settings,
        &request,
        &mut harnesses,
        &mut SystemClock,
        &mut |event| {
            if kept.is_ok() {
                kept = record::append_planner(folder, event, now_ms());
            }
        },
    );
    kept.map_err(|error| format!("cannot append planner events: {error}"))?;
    Ok(judge(outcome))
}

/// Turns the runner's outcome into the facts the record needs.
///
/// Implements: rust-plan/plan-run-worker
fn judge(outcome: Result<RunOutcome, osq_kernel_runners::RunError>) -> Ran {
    let Ok(outcome) = outcome else {
        return failed(None, false, false);
    };
    match outcome {
        RunOutcome::Exited(exit) => Ran {
            exit_code: Some(exit.exit_code),
            timed_out: exit.timed_out,
            paused: false,
            error: exit.error,
        },
        RunOutcome::Paused(pause) => Ran {
            exit_code: None,
            timed_out: false,
            paused: true,
            error: pause.error,
        },
        RunOutcome::StartFailed { error, .. } => failed(None, false, false).with_error(error),
    }
}

/// The facts for a run that never exited.
///
/// Implements: rust-plan/plan-run-worker
fn failed(exit_code: Option<i32>, timed_out: bool, paused: bool) -> Ran {
    Ran {
        exit_code,
        timed_out,
        paused,
        error: None,
    }
}

impl Ran {
    /// Replaces the run's error text.
    ///
    /// Implements: rust-plan/plan-run-worker
    fn with_error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }
}

/// Builds the runner settings for the planner role.
///
/// Implements: rust-plan/plan-run-worker
fn runner_settings(config: &Config) -> RunnerSettings {
    let role = RoleSettings {
        harness: config.planner.harness.as_str().to_owned(),
        model: config.planner.model.clone(),
        timeout: Some(config.timeouts.task_timeout),
    };
    RunnerSettings {
        executor: role.clone(),
        planner: role.clone(),
        validator: role,
        agent_env: Vec::new(),
        start_retries: 0,
        retry_delay: Duration::ZERO,
        usage_limit_wait: USAGE_LIMIT_WAIT,
        stall: Some(config.timeouts.task_stall),
    }
}
