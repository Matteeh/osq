//! The lists step: banned words, traceability and land.

use toml::Table;

use crate::blocks::{self, BannedWord, LandConfig, TraceabilityConfig};
use crate::error::ConfigError;

/// The list settings `osq.toml` gives `Config`.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) struct ListSettings {
    /// The words the project bans from its code.
    pub(super) banned_words: Vec<BannedWord>,
    /// The scenario traceability settings.
    pub(super) traceability: TraceabilityConfig,
    /// The land settings.
    pub(super) land: LandConfig,
}

/// Reads `bannedWords`, `traceability` and `land` in the config file's order.
///
/// # Errors
///
/// Returns the first wrong type or refused value among them.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) fn read_lists(table: &Table) -> Result<ListSettings, ConfigError> {
    let banned_words = blocks::banned_words::read_banned_words(table.get("bannedWords"))?;
    let traceability = blocks::traceability::read_traceability(table.get("traceability"))?;
    let land = blocks::land::read_land(table.get("land"))?;
    Ok(ListSettings {
        banned_words,
        traceability,
        land,
    })
}
