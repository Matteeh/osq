//! The `[autopilot]` table and what blocks autopilot from planning.

use toml::Table;

use crate::config::Config;
use crate::error::ConfigError;
use crate::roles::Harness;

use super::value;

/// The `autopilot` keys `osq.toml` may hold, in reading order.
const KEYS: &[&str] = &["enabled", "maxPlanners"];

/// The default `autopilot.enabled`.
const DEFAULT_ENABLED: bool = false;
/// The default `autopilot.maxPlanners`.
const DEFAULT_MAX_PLANNERS: u32 = 1;

/// The autopilot settings `osq.toml`'s `[autopilot]` table holds.
///
/// Implements: rust-config/autopilot-settings
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutopilotConfig {
    /// Whether autopilot plans and approves queue items by itself.
    pub enabled: bool,
    /// The most planners autopilot runs at once.
    pub max_planners: u32,
}

impl Default for AutopilotConfig {
    fn default() -> Self {
        Self {
            enabled: DEFAULT_ENABLED,
            max_planners: DEFAULT_MAX_PLANNERS,
        }
    }
}

/// Reads `osq.toml`'s `[autopilot]` table over its defaults.
///
/// # Errors
///
/// Returns the first unknown key, wrong type or refused value in reading order.
///
/// Implements: rust-config/autopilot-settings
pub(crate) fn read_autopilot(table: &Table) -> Result<AutopilotConfig, ConfigError> {
    value::check_keys(table, KEYS, "autopilot")?;
    Ok(AutopilotConfig {
        enabled: value::boolean(table, "autopilot.enabled")?.unwrap_or(DEFAULT_ENABLED),
        max_planners: max_planners(table)?,
    })
}

/// Reads the optional `autopilot.maxPlanners` over `1`.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not a TOML integer and
/// `ConfigError::InvalidValue` when it is below one or exceeds a `u32`.
///
/// Implements: rust-config/autopilot-settings
fn max_planners(table: &Table) -> Result<u32, ConfigError> {
    let Some(raw) = value::positive_integer(table, "autopilot.maxPlanners")? else {
        return Ok(DEFAULT_MAX_PLANNERS);
    };
    u32::try_from(raw).map_err(|_| ConfigError::InvalidValue {
        key: "autopilot.maxPlanners".to_owned(),
        reason: value::MUST_BE_POSITIVE.to_owned(),
    })
}

/// The reason autopilot cannot plan with `config`, or `None` when it can.
///
/// Implements: rust-config/autopilot-blocker
#[must_use]
pub fn autopilot_blocker(config: &Config) -> Option<String> {
    if !config.planner_named {
        return Some(
            "osq.toml names no planner; add a [planner] table with harness and model".to_owned(),
        );
    }
    if config.planner.harness != Harness::Pi {
        return Some(format!(
            "the [planner] harness is {}; Rust autopilot plans with pi only",
            config.planner.harness.as_str()
        ));
    }
    if !config.vcs.enabled {
        return Some("vcs.enabled is off; autopilot plans in git worktrees".to_owned());
    }
    None
}
