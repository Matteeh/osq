//! Starting a program and orchestrating its readers and deadlines.

use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Instant;

use super::readers::{Message, spawn_stderr_reader, spawn_stdout_reader, spawn_waiter};
use super::record::{ProcessRecord, live_start_ticks, remove_record, write_record};
use super::state::RunState;
use super::{ProcessError, ProcessOutcome, ProcessSpec, ProcessWatch};

/// Runs one program with its declared environment and forwards its stdout lines.
///
/// Each non-blank stdout line is passed to `on_line` on the calling thread as it
/// arrives. stderr is collected whole. A timeout stops the program's group with
/// `SIGTERM`, then kills it with `SIGKILL` after `spec.kill_grace`. The group is
/// killed once more when the run ends, so no child outlives it.
///
/// # Errors
///
/// Returns [`ProcessError::Spawn`] when the program cannot be started.
///
/// # Panics
///
/// Panics when the child has no stdout or stderr pipe, which cannot happen
/// because the runner pipes both.
///
/// Implements: rust-harnesses/process-runner
/// Implements: rust-harnesses/process-groups
pub fn run_process(
    spec: &ProcessSpec,
    on_line: &mut dyn FnMut(&str),
) -> Result<ProcessOutcome, ProcessError> {
    run_process_until(spec, &mut |line| {
        on_line(line);
        false
    })
}

/// Runs one program watched for a stall and recorded while it runs.
///
/// Behaves as [`run_process`], with the watch's stall and record. When the
/// program writes no stdout line for the stall time, counted from its start
/// and then from its last line, the run is stopped through its group and its
/// outcome is stalled.
///
/// # Errors
///
/// Returns [`ProcessError::Spawn`] when the program cannot be started.
///
/// # Panics
///
/// Panics when the child has no stdout or stderr pipe, which cannot happen
/// because the runner pipes both.
///
/// Implements: rust-harnesses/process-stall
/// Implements: rust-harnesses/process-records
pub fn run_process_watched(
    spec: &ProcessSpec,
    watch: &ProcessWatch,
    on_line: &mut dyn FnMut(&str),
) -> Result<ProcessOutcome, ProcessError> {
    run_watched_until(spec, watch, &mut |line| {
        on_line(line);
        false
    })
}

/// Runs one program and stops it after the first line `on_line` accepts.
///
/// Behaves as [`run_process_watched`] with a default watch, except that the
/// first `true` from `on_line` asks the program's group to stop with `SIGTERM`
/// after `spec.kill_grace`, then kills it with `SIGKILL` after another
/// `spec.kill_grace`. A stop is not a timeout; a timeout still ends the run as
/// [`run_process`] says.
///
/// # Errors
///
/// Returns [`ProcessError::Spawn`] when the program cannot be started.
///
/// # Panics
///
/// Panics when the child has no stdout or stderr pipe, which cannot happen
/// because the runner pipes both.
///
/// Implements: rust-harnesses/process-stop-after-a-line
pub fn run_process_until(
    spec: &ProcessSpec,
    on_line: &mut dyn FnMut(&str) -> bool,
) -> Result<ProcessOutcome, ProcessError> {
    run_watched_until(spec, &ProcessWatch::default(), on_line)
}

/// Runs one program with the given watch and stop-after-line callback.
fn run_watched_until(
    spec: &ProcessSpec,
    watch: &ProcessWatch,
    on_line: &mut dyn FnMut(&str) -> bool,
) -> Result<ProcessOutcome, ProcessError> {
    let mut child = spawn(spec)?;
    let pid = child.id();
    let record = watch.record.as_deref();
    if let Some(path) = record {
        let record = ProcessRecord {
            pid,
            pgid: pid,
            start_ticks: live_start_ticks(pid),
        };
        write_record(path, &record);
    }
    let exited = Arc::new(AtomicBool::new(false));
    let (sender, receiver) = channel();
    let stdout = child
        .stdout
        .take()
        .expect("stdout is piped when the child is spawned");
    let stderr = child
        .stderr
        .take()
        .expect("stderr is piped when the child is spawned");
    spawn_stdout_reader(stdout, sender.clone());
    spawn_stderr_reader(stderr, sender.clone());
    spawn_waiter(child, sender, Arc::clone(&exited));
    let mut state = RunState::new(spec.timeout, spec.kill_grace, watch.stall);
    receive(&receiver, &mut state, on_line, pid, &exited);
    signal_group(pid, "KILL");
    if let Some(path) = record {
        remove_record(path);
    }
    Ok(ProcessOutcome {
        exit_code: state.exit_code(),
        timed_out: state.timed_out(),
        stalled: state.stalled(),
        stderr: state.stderr(),
    })
}

/// Starts the program in its own group with only the declared environment.
fn spawn(spec: &ProcessSpec) -> Result<Child, ProcessError> {
    Command::new(&spec.program)
        .args(&spec.args)
        .current_dir(&spec.cwd)
        .env_clear()
        .envs(&spec.env)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|error| ProcessError::Spawn {
            program: spec.program.clone(),
            message: error.to_string(),
        })
}

/// Receives lines and the exit on one channel until every deadline has passed.
fn receive(
    receiver: &Receiver<Message>,
    state: &mut RunState,
    on_line: &mut dyn FnMut(&str) -> bool,
    pid: u32,
    exited: &Arc<AtomicBool>,
) {
    while !state.finished() {
        match state.deadline() {
            Some(deadline) => {
                let wait = deadline.saturating_duration_since(Instant::now());
                match receiver.recv_timeout(wait) {
                    Ok(message) => state.apply(message, on_line),
                    Err(RecvTimeoutError::Timeout) => state.fire_due(pid, exited),
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            None => match receiver.recv() {
                Ok(message) => state.apply(message, on_line),
                Err(_) => break,
            },
        }
    }
}

/// Asks one program's whole process group to stop or die through `kill`.
///
/// A group already gone is no error, so what `kill` says about it is dropped.
///
/// Implements: rust-harnesses/process-groups
pub(crate) fn signal_group(pid: u32, name: &str) {
    let _ = Command::new("kill")
        .arg(format!("-{name}"))
        .arg("--")
        .arg(format!("-{pid}"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
