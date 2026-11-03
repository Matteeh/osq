//! The run settings step: concurrency, timeouts and version control.

use toml::Table;

use crate::blocks::{self, Timeouts, VcsConfig};
use crate::error::ConfigError;

use super::table::table_or;

/// The run settings `osq.toml` gives `Config`.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) struct RunSettings {
    /// How many tasks osq runs at once.
    pub(super) max_concurrency: u64,
    /// Every timeout osq applies.
    pub(super) timeouts: Timeouts,
    /// The version control settings.
    pub(super) vcs: VcsConfig,
}

/// Reads `maxConcurrency`, `timeouts` and `vcs` in the config file's order.
///
/// # Errors
///
/// Returns the first wrong type or refused value among them.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) fn read_run_settings(table: &Table) -> Result<RunSettings, ConfigError> {
    let max_concurrency = blocks::value::positive_integer(table, "maxConcurrency")?
        .unwrap_or(super::DEFAULT_MAX_CONCURRENCY);
    let timeouts = table_or(
        table,
        "timeouts",
        blocks::timeouts::read_timeouts,
        Timeouts::default,
    )?;
    let vcs = table_or(table, "vcs", blocks::vcs::read_vcs, VcsConfig::default)?;
    Ok(RunSettings {
        max_concurrency,
        timeouts,
        vcs,
    })
}
