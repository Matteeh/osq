//! The supervisor mode: one loop, restarted as its exits and its record decide.

use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use osq_core::{FeatureError, Output};
use osq_kernel_loop::{Clock, SystemClock};
use osq_kernel_storage::append_line;

use crate::feature::{Setup, failed};
use crate::service::{
    LoopExit, append_watch_log, next_restart, record_names_pid, write_service_record,
};

/// How often the supervisor checks its loop and its record.
const STEP: Duration = Duration::from_millis(100);

/// The record name the supervisor owns.
const SERVICE: &str = "service";

/// Runs the supervisor mode: one loop, restarted until the record is gone.
///
/// # Errors
///
/// Returns `Failed` only when the service record cannot be written.
///
/// Implements: rust-watch/watch-supervisor
pub(crate) fn run(setup: &Setup) -> Result<Output, FeatureError> {
    let pid = std::process::id();
    let clock = SystemClock;
    write_service_record(&setup.dir, pid, clock.now_ms(), &setup.log)
        .map_err(|error| failed(error.to_string()))?;
    let mut delay = setup.config.watch.restart_delay;
    loop {
        if !record_names_pid(&setup.dir, SERVICE, pid) {
            return Ok(Output::text(""));
        }
        let started = Instant::now();
        let mut spawned = spawn_loop(setup);
        let exit = match &mut spawned {
            Ok(child) => match wait_for_loop(setup, pid, child) {
                Some(exit) => exit,
                None => return Ok(stop_and_end(child)),
            },
            Err(exit) => exit.clone(),
        };
        let restart = next_restart(&exit, started.elapsed(), delay, &setup.config.watch);
        log_line(setup, clock.now_ms(), &restart.line);
        delay = restart.next_delay;
        if !record_survives(setup, pid, restart.wait) {
            return Ok(Output::text(""));
        }
    }
}

/// Starts the loop with the service's log as its output.
///
/// The loop runs in the supervisor's own process group, and a program that
/// cannot be started is `LoopExit::NotStarted` with the error's text. Its two
/// output streams are appended to the log a line at a time, through the
/// storage kernel's own appender.
fn spawn_loop(setup: &Setup) -> Result<Child, LoopExit> {
    let mut child = Command::new(&setup.program)
        .args(["watch", "--worker"])
        .current_dir(&setup.root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| LoopExit::NotStarted(error.to_string()))?;
    if let Some(stdout) = child.stdout.take() {
        forward(stdout, setup.log.clone());
    }
    if let Some(stderr) = child.stderr.take() {
        forward(stderr, setup.log.clone());
    }
    Ok(child)
}

/// Appends one pipe's lines to the log on a thread of its own.
fn forward(stream: impl Read + Send + 'static, log: PathBuf) {
    std::thread::spawn(move || {
        for line in BufReader::new(stream).lines().map_while(Result::ok) {
            let _ = append_line(&log, &line);
        }
    });
}

/// Waits for the loop to end, or for its record to stop naming `pid`.
fn wait_for_loop(setup: &Setup, pid: u32, child: &mut Child) -> Option<LoopExit> {
    loop {
        if !record_names_pid(&setup.dir, SERVICE, pid) {
            return None;
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Some(exit_of(status));
        }
        std::thread::sleep(STEP);
    }
}

/// Waits `wait` for the record to go, checking it every step.
///
/// Gives `true` while the record still names `pid` when the wait is over.
fn record_survives(setup: &Setup, pid: u32, wait: Duration) -> bool {
    let deadline = Instant::now() + wait;
    loop {
        if !record_names_pid(&setup.dir, SERVICE, pid) {
            return false;
        }
        let now = Instant::now();
        if now >= deadline {
            return true;
        }
        std::thread::sleep(STEP.min(deadline - now));
    }
}

/// Kills the loop, waits for it and gives the supervisor's empty output.
fn stop_and_end(child: &mut Child) -> Output {
    let _ = child.kill();
    let _ = child.wait();
    Output::text("")
}

/// Reads how the loop's process ended.
fn exit_of(status: ExitStatus) -> LoopExit {
    match status.code() {
        Some(code) => LoopExit::Code(code),
        None => LoopExit::Signal(status.signal().unwrap_or_default()),
    }
}

/// Appends one line to the log, failing nothing.
fn log_line(setup: &Setup, now_ms: i64, line: &str) {
    let _ = append_watch_log(&setup.log, setup.config.watch.log_max_bytes, now_ms, line);
}
