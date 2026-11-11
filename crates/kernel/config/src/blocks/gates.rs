//! The `[gates]` table and its TypeScript defaults.

use std::time::Duration;

use toml::Table;

use crate::error::ConfigError;

use super::value;

/// The `gates` keys `osq.toml` may hold, in reading order.
const KEYS: &[&str] = &[
    "autoRetries",
    "commitRetries",
    "providerRetries",
    "providerRetryDelaySeconds",
];

/// TypeScript's default for `gates.autoRetries`.
const DEFAULT_AUTO_RETRIES: u64 = 1;
/// TypeScript's default for `gates.commitRetries`.
const DEFAULT_COMMIT_RETRIES: u64 = 2;
/// TypeScript's default for `gates.providerRetries`.
const DEFAULT_PROVIDER_RETRIES: u64 = 3;
/// TypeScript's default for `gates.providerRetryDelaySeconds`, in seconds.
const DEFAULT_PROVIDER_RETRY_DELAY_SECONDS: u64 = 300;

/// The gates a run applies, as `osq.toml`'s `[gates]` table holds them.
///
/// Implements: rust-config/gate-settings
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gates {
    /// The automatic retries the retry feature may spend on a dead task.
    pub auto_retries: u64,
    /// The catch-ups a run may try after a `commit_failed` halt.
    pub commit_retries: u64,
    /// The automatic retries a `provider_unavailable` death may get.
    pub provider_retries: u64,
    /// The wait after a `provider_unavailable` death.
    pub provider_retry_delay: Duration,
}

impl Default for Gates {
    fn default() -> Self {
        Self {
            auto_retries: DEFAULT_AUTO_RETRIES,
            commit_retries: DEFAULT_COMMIT_RETRIES,
            provider_retries: DEFAULT_PROVIDER_RETRIES,
            provider_retry_delay: Duration::from_secs(DEFAULT_PROVIDER_RETRY_DELAY_SECONDS),
        }
    }
}

/// Reads `osq.toml`'s `[gates]` table over the defaults.
///
/// # Errors
///
/// Returns the first unknown key, wrong type or refused value in reading order.
///
/// Implements: rust-config/gate-settings
pub(crate) fn read_gates(table: &Table) -> Result<Gates, ConfigError> {
    value::check_keys(table, KEYS, "gates")?;
    let auto_retries =
        value::non_negative_integer(table, "gates.autoRetries")?.unwrap_or(DEFAULT_AUTO_RETRIES);
    let commit_retries = value::non_negative_integer(table, "gates.commitRetries")?
        .unwrap_or(DEFAULT_COMMIT_RETRIES);
    let provider_retries = value::non_negative_integer(table, "gates.providerRetries")?
        .unwrap_or(DEFAULT_PROVIDER_RETRIES);
    let provider_retry_delay_seconds =
        value::non_negative_integer(table, "gates.providerRetryDelaySeconds")?
            .unwrap_or(DEFAULT_PROVIDER_RETRY_DELAY_SECONDS);
    Ok(Gates {
        auto_retries,
        commit_retries,
        provider_retries,
        provider_retry_delay: Duration::from_secs(provider_retry_delay_seconds),
    })
}
