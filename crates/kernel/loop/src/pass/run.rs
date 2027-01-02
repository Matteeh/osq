//! The loop's run: a pass, the watched state folders, the caller's stop rule
//! and the sleep until the next pass.

use std::time::Duration;

use super::report::PassReport;
use super::runtime::Loop;
use super::time::now_ms;
use crate::pass_input::PassError;
use crate::wake::Wake;

/// Gives how long the loop sleeps before its next pass: the shorter of the
/// poll and the time to the earliest deadline, and zero once it has passed.
///
/// Implements: rust-loop/wake-timing
#[must_use]
pub fn wake_after(now_ms: i64, poll: Duration, deadline_ms: Option<i64>) -> Duration {
    let Some(deadline) = deadline_ms else {
        return poll;
    };
    let remaining = deadline.saturating_sub(now_ms);
    if remaining <= 0 {
        return Duration::ZERO;
    }
    let to_deadline = Duration::from_millis(u64::try_from(remaining).unwrap_or(u64::MAX));
    poll.min(to_deadline)
}

/// A source of the current epoch time in milliseconds.
///
/// Implements: rust-loop/loop-run
pub trait Clock {
    /// The current epoch time in milliseconds.
    ///
    /// Implements: rust-loop/loop-run
    fn now_ms(&self) -> i64;
}

/// The system clock, which reads the real time.
///
/// Implements: rust-loop/loop-run
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    /// The current epoch time in milliseconds.
    ///
    /// Implements: rust-loop/loop-run
    fn now_ms(&self) -> i64 {
        now_ms()
    }
}

impl Loop {
    /// Repeats a pass, the watched state folders, the caller's stop rule and
    /// a sleep until the next pass.
    ///
    /// # Errors
    ///
    /// Returns a pass error as it is, and a [`crate::WakeError`] as
    /// [`PassError::Io`] with its path and message.
    ///
    /// Implements: rust-loop/loop-run
    pub fn run(
        &mut self,
        wake: &mut Wake,
        clock: &dyn Clock,
        until: &mut dyn FnMut(&PassReport) -> bool,
    ) -> Result<(), PassError> {
        self.wake = Some(wake.sender());
        loop {
            let report = self.pass(clock.now_ms())?;
            wake.watch_runs(&report.runs)
                .map_err(|error| PassError::Io {
                    file: error.path,
                    message: error.message,
                })?;
            if until(&report) {
                return Ok(());
            }
            let timeout = wake_after(clock.now_ms(), report.poll, report.deadline_ms);
            let _ = wake.wait(timeout);
        }
    }
}
