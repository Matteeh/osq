//! The `[watch]` table and its defaults.

use std::time::Duration;

use toml::{Table, Value};

use crate::error::ConfigError;

use super::value::{self, A_TABLE};

/// The `watch` keys `osq.toml` may hold.
const KEYS: &[&str] = &["pollSeconds"];

/// How long the loop sleeps between passes when `watch.pollSeconds` is unset.
const DEFAULT_POLL_SECONDS: u64 = 30;

/// The watch settings `osq.toml`'s `[watch]` table holds.
///
/// Implements: rust-config/watch-settings
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WatchConfig {
    /// How long the loop sleeps at most between passes.
    pub poll: Duration,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            poll: Duration::from_secs(DEFAULT_POLL_SECONDS),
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
    Ok(WatchConfig { poll: poll(table)? })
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
