//! The checks step: lint limits, gates and plan reporting.

use toml::Table;

use crate::blocks::{self, Gates, Limits, Planning};
use crate::error::ConfigError;

use super::table::table_or;

/// The check settings `osq.toml` gives `Config`.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) struct CheckSettings {
    /// Every lint limit osq applies.
    pub(super) limits: Limits,
    /// The gates a run applies.
    pub(super) gates: Gates,
    /// The plan report's measurement settings.
    pub(super) planning: Planning,
}

/// Reads `limits`, `gates` and `planning` in the config file's order.
///
/// # Errors
///
/// Returns the first wrong type or refused value among them.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) fn read_checks(table: &Table) -> Result<CheckSettings, ConfigError> {
    let limits = table_or(
        table,
        "limits",
        blocks::limits::read_limits,
        Limits::default,
    )?;
    let gates = table_or(table, "gates", blocks::gates::read_gates, Gates::default)?;
    let planning = table_or(
        table,
        "planning",
        blocks::planning::read_planning,
        Planning::default,
    )?;
    Ok(CheckSettings {
        limits,
        gates,
        planning,
    })
}
