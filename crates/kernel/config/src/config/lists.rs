//! The lists step: banned words, traceability, land, watch and autopilot.

use osq_core::NoticeLimits;
use toml::Table;

use crate::blocks::{
    self, AutopilotConfig, BannedWord, FormatConfig, LandConfig, RetryConfig, ServeConfig,
    StateConfig, TraceabilityConfig, WatchConfig,
};
use crate::error::ConfigError;

use super::table::table_or;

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
    /// The autopilot settings.
    pub(super) autopilot: AutopilotConfig,
    /// Each language's format command.
    pub(super) format: FormatConfig,
    /// The retry settings.
    pub(super) retry: RetryConfig,
    /// The server settings.
    pub(super) serve: ServeConfig,
    /// The notice settings.
    pub(super) notices: NoticeLimits,
    /// The state settings.
    pub(super) state: StateConfig,
}

/// Reads `bannedWords`, `traceability`, `land`, `watch`, `autopilot` and
/// `format` in the config file's order.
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
    let autopilot = table_or(
        table,
        "autopilot",
        blocks::autopilot::read_autopilot,
        AutopilotConfig::default,
    )?;
    let format = table_or(
        table,
        "format",
        blocks::format::read_format,
        FormatConfig::default,
    )?;
    let retry = table_or(
        table,
        "retry",
        blocks::retry::read_retry,
        RetryConfig::default,
    )?;
    let serve = table_or(
        table,
        "serve",
        blocks::serve::read_serve,
        ServeConfig::default,
    )?;
    let notices = table_or(
        table,
        "notices",
        blocks::notices::read_notices,
        NoticeLimits::default,
    )?;
    let state = table_or(
        table,
        "state",
        blocks::state::read_state,
        StateConfig::default,
    )?;
    Ok(ListSettings {
        banned_words,
        traceability,
        land,
        watch,
        autopilot,
        format,
        retry,
        serve,
        notices,
        state,
    })
}
