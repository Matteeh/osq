//! What a supervisor does after its loop ends, with no IO.

use std::time::Duration;

use osq_kernel_config::WatchConfig;

/// How a loop ended.
///
/// Implements: rust-watch/restart-rule
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoopExit {
    /// The loop's process exited with this code.
    Code(i32),
    /// The loop's process was killed by this signal number.
    Signal(i32),
    /// The loop could not be started, with the error's text.
    NotStarted(String),
}

/// What the supervisor does after its loop ends.
///
/// Implements: rust-watch/restart-rule
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Restart {
    /// How long to wait before the next start.
    pub wait: Duration,
    /// The delay to use after that start.
    pub next_delay: Duration,
    /// The log line describing the restart.
    pub line: String,
}

/// Decides what the supervisor does after its loop ends.
///
/// A new build, `Code(75)`, restarts at once with the configured delay. Any
/// other exit waits the delay so far, or the configured delay after a
/// healthy run longer than the configured maximum, and doubles the wait up
/// to that maximum.
///
/// Implements: rust-watch/restart-rule
#[must_use]
pub fn next_restart(
    exit: &LoopExit,
    ran: Duration,
    delay: Duration,
    watch: &WatchConfig,
) -> Restart {
    if matches!(exit, LoopExit::Code(75)) {
        return Restart {
            wait: Duration::ZERO,
            next_delay: watch.restart_delay,
            line: "new osq build; restarting the loop".to_owned(),
        };
    }
    let wait = if ran > watch.restart_max_delay {
        watch.restart_delay
    } else {
        delay
    };
    let next_delay = wait.saturating_mul(2).min(watch.restart_max_delay);
    Restart {
        wait,
        next_delay,
        line: format!("{}; restarting in {}s", what(exit), wait.as_secs()),
    }
}

/// What ended the loop, as the restart line names it.
fn what(exit: &LoopExit) -> String {
    match exit {
        LoopExit::Code(code) => format!("loop exited with {code}"),
        LoopExit::Signal(signal) => format!("loop exited with signal {signal}"),
        LoopExit::NotStarted(text) => format!("loop could not start: {text}"),
    }
}
