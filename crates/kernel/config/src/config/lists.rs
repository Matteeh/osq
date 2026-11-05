//! The lists step: banned words, traceability, land and watch.

use toml::Table;

use crate::blocks::{self, BannedWord, LandConfig, TraceabilityConfig, WatchConfig};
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
    /// The watch settings.
    pub(super) watch: WatchConfig,
}

/// Reads `bannedWords`, `traceability`, `land` and `watch` in the config
/// file's order.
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
    let watch = blocks::watch::read_watch(table.get("watch"))?;
    Ok(ListSettings {
        banned_words,
        traceability,
        land,
        watch,
    })
}
