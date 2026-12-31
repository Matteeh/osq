//! Starting the plan worker detached from the terminal.

use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use osq_core::FeatureError;
use osq_core::event::AutoSteerOutcome;
use osq_kernel_storage::{ChangeState, StateRecord, read_plan_run};

use super::checks;

/// The proc filesystem the live-planner check reads.
const PROC_ROOT: &str = "/proc";

/// Linux's `O_APPEND`, so the log keeps every write at its end.
const LOG_APPEND: i32 = 0o2000;

/// Starts the plan worker detached and records its pid.
///
/// # Errors
///
/// Returns a `Failed` error for command `plan` when a check refuses the run,
/// when a planner is already live, when the program or its log cannot be
/// started, or when the record cannot be written.
///
/// Implements: rust-plan/plan-run-start
pub(crate) fn run(
    root: &Path,
    id: &str,
    notes: Option<&str>,
    now_ms: i64,
    program: Option<&Path>,
) -> Result<String, FeatureError> {
    let accepted = checks::checks(root, id)?;
    refuse_running(&accepted)?;
    let program = program_path(program)?;
    let log = open_log(&accepted.folder)?;
    let errors = log.try_clone().map_err(failed)?;
    let mut command = Command::new(&program);
    command.args(["plan", accepted.name.as_str(), "--run", "--worker"]);
    if let Some(notes) = notes {
        command.args(["--notes", notes]);
    }
    let child = command
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(errors))
        .process_group(0)
        .spawn()
        .map_err(|error| failed(format!("cannot start the planner: {error}")))?;
    let pid = child.id();
    super::record::write_started(&accepted.folder, now_ms, pid)?;
    let path = StateRecord::PlanRun.path_in(&format!("openspec/changes/{}", accepted.name));
    Ok(format!(
        "Planner started for {} (pid {pid}). Its outcome goes to {path}.\n",
        accepted.name
    ))
}

/// Refuses a change whose planner run is still live.
///
/// Implements: rust-plan/plan-run-start
fn refuse_running(accepted: &checks::Accepted) -> Result<(), FeatureError> {
    let Some(record) = read_plan_run(&accepted.folder, Path::new(PROC_ROOT)) else {
        return Ok(());
    };
    if record.outcome != AutoSteerOutcome::Running {
        return Ok(());
    }
    Err(failed(format!(
        "a planner is already running for {} since {}",
        accepted.name,
        minute(&record.at)
    )))
}

/// The program the detached planner starts.
///
/// Implements: rust-plan/plan-run-start
fn program_path(program: Option<&Path>) -> Result<PathBuf, FeatureError> {
    match program {
        Some(program) => Ok(program.to_path_buf()),
        None => std::env::current_exe()
            .map_err(|error| failed(format!("cannot name the osq program: {error}"))),
    }
}

/// Creates the log's folder and opens the log so writes append to it.
///
/// Implements: rust-plan/plan-run-start
fn open_log(folder: &Path) -> Result<File, FeatureError> {
    let logs = ChangeState::at(folder).log_folder();
    fs::create_dir_all(&logs).map_err(failed)?;
    OpenOptions::new()
        .create(true)
        .write(true)
        .custom_flags(LOG_APPEND)
        .open(logs.join("plan-run.log"))
        .map_err(failed)
}

/// Writes an ISO timestamp as `YYYY-MM-DD HH:MM UTC`.
///
/// Implements: rust-plan/plan-run-start
fn minute(at: &str) -> String {
    let (Some(date), Some(hour_minute)) = (at.get(..10), at.get(11..16)) else {
        return at.to_owned();
    };
    if at.as_bytes()[10] != b'T' {
        return at.to_owned();
    }
    format!("{date} {hour_minute} UTC")
}

/// Builds the `plan` command's failure error.
///
/// Implements: rust-plan/plan-run-start
fn failed(error: impl std::fmt::Display) -> FeatureError {
    FeatureError::failed("plan", error.to_string())
}
