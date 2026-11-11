//! The `[watch]` table and its defaults.

use std::time::Duration;

use toml::{Table, Value};

use crate::error::ConfigError;

use super::value::{self, A_TABLE};

/// The `watch` keys `osq.toml` may hold.
const KEYS: &[&str] = &[
    "pollSeconds",
    "restartDelaySeconds",
    "restartMaxDelaySeconds",
    "stopWaitSeconds",
    "logMaxBytes",
];

/// How long the loop sleeps between passes when `watch.pollSeconds` is unset.
const DEFAULT_POLL_SECONDS: u64 = 30;
/// TypeScript's default for `watch.restartDelaySeconds`, in seconds.
const DEFAULT_RESTART_DELAY_SECONDS: u64 = 5;
/// TypeScript's default for `watch.restartMaxDelaySeconds`, in seconds.
const DEFAULT_RESTART_MAX_DELAY_SECONDS: u64 = 300;
/// TypeScript's default for `watch.stopWaitSeconds`, in seconds.
const DEFAULT_STOP_WAIT_SECONDS: u64 = 15;
/// TypeScript's default for `watch.logMaxBytes`, in bytes.
const DEFAULT_LOG_MAX_BYTES: u64 = 10_485_760;

/// The watch settings `osq.toml`'s `[watch]` table holds.
///
/// Implements: rust-config/watch-settings
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WatchConfig {
    /// How long the loop sleeps at most between passes.
    pub poll: Duration,
    /// How long the supervisor waits before it restarts a failed loop.
    pub restart_delay: Duration,
    /// The longest wait between a failed loop's restarts.
    pub restart_max_delay: Duration,
    /// How long `osq watch --stop` waits for the service to end.
    pub stop_wait: Duration,
    /// The size above which the service's log is rotated.
    pub log_max_bytes: u64,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            poll: Duration::from_secs(DEFAULT_POLL_SECONDS),
            restart_delay: Duration::from_secs(DEFAULT_RESTART_DELAY_SECONDS),
            restart_max_delay: Duration::from_secs(DEFAULT_RESTART_MAX_DELAY_SECONDS),
            stop_wait: Duration::from_secs(DEFAULT_STOP_WAIT_SECONDS),
            log_max_bytes: DEFAULT_LOG_MAX_BYTES,
        }
    }
}

/// Reads `osq.toml`'s raw `watch` value, absent while unset.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not a table and the
/// first unknown key, wrong type or refused value in reading order otherwise.
///
/// Implements: rust-config/watch-settings
pub(crate) fn read_watch(raw: Option<&Value>) -> Result<WatchConfig, ConfigError> {
    let Some(raw) = raw else {
        return Ok(WatchConfig::default());
    };
    let Value::Table(table) = raw else {
        return Err(ConfigError::WrongType {
            key: "watch".to_owned(),
            expected: A_TABLE,
        });
    };
    value::check_keys(table, KEYS, "watch")?;
    Ok(WatchConfig {
        poll: poll(table)?,
        restart_delay: restart_delay(table)?,
        restart_max_delay: restart_max_delay(table)?,
        stop_wait: stop_wait(table)?,
        log_max_bytes: log_max_bytes(table)?,
    })
}

/// Reads the optional `watch.pollSeconds` over the default poll.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` or `ConfigError::InvalidValue` per the
/// shared integer rule.
///
/// Implements: rust-config/watch-settings
fn poll(table: &Table) -> Result<Duration, ConfigError> {
    value::positive_integer(table, "watch.pollSeconds")
        .map(|value| Duration::from_secs(value.unwrap_or(DEFAULT_POLL_SECONDS)))
}

/// Reads the optional `watch.restartDelaySeconds` over the default delay.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` or `ConfigError::InvalidValue` per the
/// shared integer rule.
///
/// Implements: rust-config/watch-settings
fn restart_delay(table: &Table) -> Result<Duration, ConfigError> {
    value::positive_integer(table, "watch.restartDelaySeconds")
        .map(|value| Duration::from_secs(value.unwrap_or(DEFAULT_RESTART_DELAY_SECONDS)))
}

/// Reads the optional `watch.restartMaxDelaySeconds` over the default cap.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` or `ConfigError::InvalidValue` per the
/// shared integer rule.
///
/// Implements: rust-config/watch-settings
fn restart_max_delay(table: &Table) -> Result<Duration, ConfigError> {
    value::positive_integer(table, "watch.restartMaxDelaySeconds")
        .map(|value| Duration::from_secs(value.unwrap_or(DEFAULT_RESTART_MAX_DELAY_SECONDS)))
}

/// Reads the optional `watch.stopWaitSeconds` over the default wait.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` or `ConfigError::InvalidValue` per the
/// shared integer rule.
///
/// Implements: rust-config/watch-settings
fn stop_wait(table: &Table) -> Result<Duration, ConfigError> {
    value::positive_integer(table, "watch.stopWaitSeconds")
        .map(|value| Duration::from_secs(value.unwrap_or(DEFAULT_STOP_WAIT_SECONDS)))
}

/// Reads the optional `watch.logMaxBytes` over the default cap.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` or `ConfigError::InvalidValue` per the
/// shared integer rule.
///
/// Implements: rust-config/watch-settings
fn log_max_bytes(table: &Table) -> Result<u64, ConfigError> {
    value::positive_integer(table, "watch.logMaxBytes")
        .map(|value| value.unwrap_or(DEFAULT_LOG_MAX_BYTES))
}
