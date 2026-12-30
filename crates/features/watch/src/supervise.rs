//! The supervisor mode: one process, restarted as it exits and its record
//! decide.

use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use osq_core::{FeatureError, Output};
use osq_kernel_loop::{Clock, SystemClock};
use osq_kernel_storage::append_line;

use crate::feature::Setup;
use crate::service::{LoopExit, Supervised, append_watch_log, next_restart, record_names_pid};

/// How often the supervisor checks its process and its record.
const STEP: Duration = Duration::from_millis(100);

/// What one supervisor keeps running and how.
pub(crate) struct Target {
    /// Whether the supervisor keeps a loop or a server.
    supervised: Supervised,
    /// The record file's name, without `.json`.
    record: &'static str,
    /// The two arguments the program is started with.
    arguments: [&'static str; 2],
    /// The log the process's output is appended to.
    log: PathBuf,
}

impl Target {
    /// The watch loop under its supervisor.
    pub(crate) fn watch(setup: &Setup) -> Self {
        Self {
            supervised: Supervised::Loop,
            record: "service",
            arguments: ["watch", "--worker"],
            log: setup.log.clone(),
        }
    }

    /// The HTTP server under its supervisor.
    pub(crate) fn server(setup: &Setup) -> Self {
        Self {
            supervised: Supervised::Server,
            record: "server",
            arguments: ["serve", "--server"],
            log: setup.dir.join("server.log"),
        }
    }
}

/// How waiting for one started process ended.
enum Outcome {
    /// The process exited and the supervisor may restart it.
    Exit(LoopExit),
    /// The loop's record went, so the supervisor stops and ends it.
    Stop,
    /// The server's record went, and the server ended by itself.
    End,
}

/// Runs the supervisor mode: one process, restarted until the record is gone.
///
/// The caller writes the supervisor's record before this runs.
///
/// # Errors
///
/// Returns `Failed` only when the supervisor log cannot be written.
///
/// Implements: rust-watch/watch-supervisor
/// Implements: rust-watch/server-supervisor
pub(crate) fn run(setup: &Setup, target: &Target) -> Result<Output, FeatureError> {
    let pid = std::process::id();
    let clock = SystemClock;
    let mut delay = setup.config.watch.restart_delay;
    loop {
        if !record_names_pid(&setup.dir, target.record, pid) {
            return Ok(Output::text(""));
        }
        let started = Instant::now();
        let mut spawned = spawn_process(setup, target);
        let exit = match &mut spawned {
            Ok(child) => match wait_for_process(setup, target, pid, child) {
                Outcome::Exit(exit) => exit,
                Outcome::Stop => return Ok(stop_and_end(child)),
                Outcome::End => return Ok(Output::text("")),
            },
            Err(exit) => exit.clone(),
        };
        let restart = next_restart(
            target.supervised,
            &exit,
            started.elapsed(),
            delay,
            &setup.config.watch,
        );
        log_line(setup, target, clock.now_ms(), &restart.line);
        delay = restart.next_delay;
        if !record_survives(setup, target, pid, restart.wait) {
            return Ok(Output::text(""));
        }
    }
}

/// Starts the supervised process with the target's log as its output.
///
/// The process runs in the supervisor's own process group, and a program
/// that cannot be started is `LoopExit::NotStarted` with the error's text.
/// Its two output streams are appended to the log a line at a time, through
/// the storage kernel's own appender.
fn spawn_process(setup: &Setup, target: &Target) -> Result<Child, LoopExit> {
    let mut child = Command::new(&setup.program)
        .args(target.arguments)
        .current_dir(&setup.root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| LoopExit::NotStarted(error.to_string()))?;
    if let Some(stdout) = child.stdout.take() {
        forward(stdout, target.log.clone());
    }
    if let Some(stderr) = child.stderr.take() {
        forward(stderr, target.log.clone());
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

/// Waits for the process to end, or for its record to stop naming `pid`.
///
/// A loop whose record goes is stopped. A server whose record goes is left
/// to notice the record and end by itself.
fn wait_for_process(setup: &Setup, target: &Target, pid: u32, child: &mut Child) -> Outcome {
    loop {
        if !record_names_pid(&setup.dir, target.record, pid) {
            return match target.supervised {
                Supervised::Loop => Outcome::Stop,
                Supervised::Server => {
                    let _ = child.wait();
                    Outcome::End
                }
            };
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Outcome::Exit(exit_of(status));
        }
        std::thread::sleep(STEP);
    }
}

/// Waits `wait` for the record to go, checking it every step.
///
/// Gives `true` while the record still names `pid` when the wait is over.
fn record_survives(setup: &Setup, target: &Target, pid: u32, wait: Duration) -> bool {
    let deadline = Instant::now() + wait;
    loop {
        if !record_names_pid(&setup.dir, target.record, pid) {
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

/// Reads how the supervised process ended.
fn exit_of(status: ExitStatus) -> LoopExit {
    match status.code() {
        Some(code) => LoopExit::Code(code),
        None => LoopExit::Signal(status.signal().unwrap_or_default()),
    }
}

/// Appends one line to the target's log, failing nothing.
fn log_line(setup: &Setup, target: &Target, now_ms: i64, line: &str) {
    let _ = append_watch_log(&target.log, setup.config.watch.log_max_bytes, now_ms, line);
}
