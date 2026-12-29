//! The `[timeouts]` table and its TypeScript defaults.

use std::time::Duration;

use toml::Table;

use crate::error::ConfigError;

use super::value;

/// The `timeouts` keys `osq.toml` may hold.
const KEYS: &[&str] = &[
    "staleLockSeconds",
    "taskTimeoutSeconds",
    "verifyTimeoutSeconds",
    "harnessPreflightSeconds",
    "harnessKillGracePeriodMs",
    "gitSeconds",
    "gitCommitSeconds",
    "gitRemoteSeconds",
    "gitWorktreeRemoveSeconds",
    "changeLockWaitSeconds",
    "changeLockRetryMs",
    "taskStallSeconds",
    "outputPollMs",
];

/// TypeScript's default for `timeouts.staleLockSeconds`, in seconds.
const DEFAULT_STALE_LOCK_SECONDS: u64 = 2700;
/// TypeScript's default for `timeouts.taskTimeoutSeconds`, in seconds.
const DEFAULT_TASK_TIMEOUT_SECONDS: u64 = 1800;
/// TypeScript's default for `timeouts.verifyTimeoutSeconds`, in seconds.
const DEFAULT_VERIFY_TIMEOUT_SECONDS: u64 = 600;
/// TypeScript's default for `timeouts.harnessPreflightSeconds`, in seconds.
const DEFAULT_HARNESS_PREFLIGHT_SECONDS: u64 = 10;
/// TypeScript's default for `timeouts.harnessKillGracePeriodMs`, in milliseconds.
const DEFAULT_HARNESS_KILL_GRACE_MILLIS: u64 = 5000;
/// TypeScript's `DEFAULT_GIT_SECONDS`, in seconds.
const DEFAULT_GIT_SECONDS: u64 = 10;
/// TypeScript's `DEFAULT_GIT_COMMIT_SECONDS`, in seconds.
const DEFAULT_GIT_COMMIT_SECONDS: u64 = 120;
/// TypeScript's `DEFAULT_GIT_REMOTE_SECONDS`, in seconds.
const DEFAULT_GIT_REMOTE_SECONDS: u64 = 120;
/// TypeScript's `DEFAULT_GIT_WORKTREE_REMOVE_SECONDS`, in seconds.
const DEFAULT_GIT_WORKTREE_REMOVE_SECONDS: u64 = 1800;
/// How long a command waits for a change lock another command holds, in
/// seconds. It has no TypeScript counterpart.
const DEFAULT_CHANGE_LOCK_WAIT_SECONDS: u64 = 30;
/// How often a waiting command retries a change lock, in milliseconds. It has
/// no TypeScript counterpart.
const DEFAULT_CHANGE_LOCK_RETRY_MILLIS: u64 = 100;
/// How long a task's harness may write no output before osq stops it, in
/// seconds. It has no TypeScript counterpart.
const DEFAULT_TASK_STALL_SECONDS: u64 = 900;
/// How often osq reads a running task's output files and checks its recorded
/// process, in milliseconds. It has no TypeScript counterpart.
const DEFAULT_OUTPUT_POLL_MILLIS: u64 = 200;

/// Every timeout osq applies, as `osq.toml`'s `[timeouts]` table holds them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    /// How long a stale `.run` lock is honoured.
    pub stale_lock: Duration,
    /// How long one task may run.
    pub task_timeout: Duration,
    /// How long a task's verify may run.
    pub verify_timeout: Duration,
    /// How long a harness preflight may take.
    pub harness_preflight: Duration,
    /// How long a killed harness has to exit.
    pub harness_kill_grace: Duration,
    /// How long one git read may take.
    pub git: Duration,
    /// How long one commit osq makes may take.
    pub git_commit: Duration,
    /// How long a remote fetch or push may take.
    pub git_remote: Duration,
    /// How long removing a worktree may take.
    pub git_worktree_remove: Duration,
    /// How long a command waits for a change lock another command holds.
    pub change_lock_wait: Duration,
    /// How often a waiting command retries a change lock.
    pub change_lock_retry: Duration,
    /// How long a task's harness may write no output before osq stops it.
    pub task_stall: Duration,
    /// How often osq reads a running task's output files and checks its
    /// recorded process.
    pub output_poll: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            stale_lock: Duration::from_secs(DEFAULT_STALE_LOCK_SECONDS),
            task_timeout: Duration::from_secs(DEFAULT_TASK_TIMEOUT_SECONDS),
            verify_timeout: Duration::from_secs(DEFAULT_VERIFY_TIMEOUT_SECONDS),
            harness_preflight: Duration::from_secs(DEFAULT_HARNESS_PREFLIGHT_SECONDS),
            harness_kill_grace: Duration::from_millis(DEFAULT_HARNESS_KILL_GRACE_MILLIS),
            git: Duration::from_secs(DEFAULT_GIT_SECONDS),
            git_commit: Duration::from_secs(DEFAULT_GIT_COMMIT_SECONDS),
            git_remote: Duration::from_secs(DEFAULT_GIT_REMOTE_SECONDS),
            git_worktree_remove: Duration::from_secs(DEFAULT_GIT_WORKTREE_REMOVE_SECONDS),
            change_lock_wait: Duration::from_secs(DEFAULT_CHANGE_LOCK_WAIT_SECONDS),
            change_lock_retry: Duration::from_millis(DEFAULT_CHANGE_LOCK_RETRY_MILLIS),
            task_stall: Duration::from_secs(DEFAULT_TASK_STALL_SECONDS),
            output_poll: Duration::from_millis(DEFAULT_OUTPUT_POLL_MILLIS),
        }
    }
}

/// Reads `osq.toml`'s `[timeouts]` table over the defaults.
///
/// # Errors
///
/// Returns the first unknown key, wrong type or refused value in reading order.
///
/// Implements: rust-config/timeouts-and-concurrency
pub(crate) fn read_timeouts(table: &Table) -> Result<Timeouts, ConfigError> {
    value::check_keys(table, KEYS, "timeouts")?;
    let defaults = Timeouts::default();
    Ok(Timeouts {
        stale_lock: seconds(table, "timeouts.staleLockSeconds", defaults.stale_lock)?,
        task_timeout: seconds(table, "timeouts.taskTimeoutSeconds", defaults.task_timeout)?,
        verify_timeout: seconds(
            table,
            "timeouts.verifyTimeoutSeconds",
            defaults.verify_timeout,
        )?,
        harness_preflight: seconds(
            table,
            "timeouts.harnessPreflightSeconds",
            defaults.harness_preflight,
        )?,
        harness_kill_grace: millis(
            table,
            "timeouts.harnessKillGracePeriodMs",
            defaults.harness_kill_grace,
        )?,
        git: seconds(table, "timeouts.gitSeconds", defaults.git)?,
        git_commit: seconds(table, "timeouts.gitCommitSeconds", defaults.git_commit)?,
        git_remote: seconds(table, "timeouts.gitRemoteSeconds", defaults.git_remote)?,
        git_worktree_remove: seconds(
            table,
            "timeouts.gitWorktreeRemoveSeconds",
            defaults.git_worktree_remove,
        )?,
        change_lock_wait: seconds(
            table,
            "timeouts.changeLockWaitSeconds",
            defaults.change_lock_wait,
        )?,
        change_lock_retry: millis(
            table,
            "timeouts.changeLockRetryMs",
            defaults.change_lock_retry,
        )?,
        task_stall: seconds(table, "timeouts.taskStallSeconds", defaults.task_stall)?,
        output_poll: millis(table, "timeouts.outputPollMs", defaults.output_poll)?,
    })
}

/// Reads one `[timeouts]` key as seconds, falling back to `default`.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` or `ConfigError::InvalidValue` per the
/// shared integer rule.
///
/// Implements: rust-config/timeouts-and-concurrency
fn seconds(table: &Table, path: &str, default: Duration) -> Result<Duration, ConfigError> {
    value::positive_integer(table, path).map(|value| value.map_or(default, Duration::from_secs))
}

/// Reads one `[timeouts]` key as milliseconds, falling back to `default`.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` or `ConfigError::InvalidValue` per the
/// shared integer rule.
///
/// Implements: rust-config/timeouts-and-concurrency
fn millis(table: &Table, path: &str, default: Duration) -> Result<Duration, ConfigError> {
    value::positive_integer(table, path).map(|value| value.map_or(default, Duration::from_millis))
}
