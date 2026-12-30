//! What a supervisor does after its loop ends, with no IO.

use std::time::Duration;

use osq_kernel_config::WatchConfig;

/// Which process a supervisor keeps running.
///
/// Implements: rust-watch/restart-rule
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supervised {
    /// The watch loop.
    Loop,
    /// The HTTP server.
    Server,
}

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
/// to that maximum. A server's lines say `server` where a loop's say `loop`.
///
/// Implements: rust-watch/restart-rule
#[must_use]
pub fn next_restart(
    supervised: Supervised,
    exit: &LoopExit,
    ran: Duration,
    delay: Duration,
    watch: &WatchConfig,
) -> Restart {
    if matches!(exit, LoopExit::Code(75)) {
        return Restart {
            wait: Duration::ZERO,
            next_delay: watch.restart_delay,
            line: format!("new osq build; restarting the {}", name(supervised)),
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
        line: format!(
            "{}; restarting in {}s",
            what(supervised, exit),
            wait.as_secs()
        ),
    }
}

/// The word restart lines use for the supervised process.
fn name(supervised: Supervised) -> &'static str {
    match supervised {
        Supervised::Loop => "loop",
        Supervised::Server => "server",
    }
}

/// What ended the supervised process, as the restart line names it.
fn what(supervised: Supervised, exit: &LoopExit) -> String {
    let label = name(supervised);
    match exit {
        LoopExit::Code(code) => format!("{label} exited with {code}"),
        LoopExit::Signal(signal) => format!("{label} exited with signal {signal}"),
        LoopExit::NotStarted(text) => format!("{label} could not start: {text}"),
    }
}
