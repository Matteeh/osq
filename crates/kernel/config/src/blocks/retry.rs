//! The `[retry]` table and its defaults.

use toml::Table;

use crate::error::ConfigError;

use super::value;

/// The `retry` keys `osq.toml` may hold.
const KEYS: &[&str] = &["fromDeadPatch"];

/// The default `retry.fromDeadPatch`.
const DEFAULT_FROM_DEAD_PATCH: bool = false;

/// The retry settings `osq.toml`'s `[retry]` table holds.
///
/// Implements: rust-config/retry-settings
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetryConfig {
    /// Whether a retry restores the dead patch of a gate-only death.
    pub from_dead_patch: bool,
}

/// Reads `osq.toml`'s `[retry]` table over its defaults.
///
/// # Errors
///
/// Returns the first unknown key, wrong type or refused value in reading order.
///
/// Implements: rust-config/retry-settings
pub(crate) fn read_retry(table: &Table) -> Result<RetryConfig, ConfigError> {
    value::check_keys(table, KEYS, "retry")?;
    Ok(RetryConfig {
        from_dead_patch: value::boolean(table, "retry.fromDeadPatch")?
            .unwrap_or(DEFAULT_FROM_DEAD_PATCH),
    })
}
