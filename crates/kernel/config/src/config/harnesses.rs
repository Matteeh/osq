//! The harness settings step: pi and the four doctor harness tables.

use toml::Table;

use crate::blocks::{self, AgyConfig, ClaudeConfig, CodexConfig, OpencodeConfig, PiConfig};
use crate::error::ConfigError;

use super::table::table_or;

/// The harness settings `osq.toml` gives `Config`.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) struct HarnessSettings {
    /// The pi harness's settings.
    pub(super) pi: PiConfig,
    /// The agy harness's settings.
    pub(super) agy: AgyConfig,
    /// The opencode harness's settings.
    pub(super) opencode: OpencodeConfig,
    /// The codex harness's settings.
    pub(super) codex: CodexConfig,
    /// The claude harness's settings.
    pub(super) claude: ClaudeConfig,
}

/// Reads `pi`, `agy`, `opencode`, `codex` and `claude` in the file's order.
///
/// # Errors
///
/// Returns the first wrong type or refused value among them.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) fn read_harnesses(table: &Table) -> Result<HarnessSettings, ConfigError> {
    let pi = table_or(table, "pi", blocks::pi::read_pi, PiConfig::default)?;
    let agy = table_or(
        table,
        "agy",
        blocks::harnesses::read_agy,
        AgyConfig::default,
    )?;
    let opencode = table_or(
        table,
        "opencode",
        blocks::harnesses::read_opencode,
        OpencodeConfig::default,
    )?;
    let codex = table_or(
        table,
        "codex",
        blocks::harnesses::read_codex,
        CodexConfig::default,
    )?;
    let claude = table_or(
        table,
        "claude",
        blocks::harnesses::read_claude,
        ClaudeConfig::default,
    )?;
    Ok(HarnessSettings {
        pi,
        agy,
        opencode,
        codex,
        claude,
    })
}
