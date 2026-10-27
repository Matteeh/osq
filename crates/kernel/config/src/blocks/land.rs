//! The `[land]` table and its TypeScript defaults.

use osq_core::LandMode;
use toml::{Table, Value};

use crate::error::ConfigError;

use super::value::{self, A_STRING};

/// The `land` keys `osq.toml` may hold.
const KEYS: &[&str] = &["default"];

/// The mode a change takes when its proposal names none.
const DEFAULT_LAND_MODE: LandMode = LandMode::Auto;

/// The `reason` text for a `land.default` value outside `auto` and `manual`.
const MUST_BE_AUTO_OR_MANUAL: &str = "must be \"auto\" or \"manual\"";

/// The land settings `osq.toml`'s `[land]` table holds.
///
/// Implements: rust-config/land-settings
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LandConfig {
    /// The mode a change takes when its proposal names none.
    pub default: LandMode,
}

impl Default for LandConfig {
    fn default() -> Self {
        Self {
            default: DEFAULT_LAND_MODE,
        }
    }
}

/// Reads `osq.toml`'s raw `land` value, absent while unset.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not a table and the
/// first unknown key, wrong type or refused value in reading order otherwise.
///
/// Implements: rust-config/land-settings
pub(crate) fn read_land(raw: Option<&Value>) -> Result<LandConfig, ConfigError> {
    let Some(raw) = raw else {
        return Ok(LandConfig::default());
    };
    let Value::Table(table) = raw else {
        return Err(ConfigError::WrongType {
            key: "land".to_owned(),
            expected: value::A_TABLE,
        });
    };
    value::check_keys(table, KEYS, "land")?;
    Ok(LandConfig {
        default: default_mode(table)?,
    })
}

/// Reads the optional `land.default` over `auto`.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not a string and
/// `ConfigError::InvalidValue` when it is neither `auto` nor `manual`.
///
/// Implements: rust-config/land-settings
fn default_mode(table: &Table) -> Result<LandMode, ConfigError> {
    let Some(value) = table.get("default") else {
        return Ok(DEFAULT_LAND_MODE);
    };
    let Value::String(mode) = value else {
        return Err(ConfigError::WrongType {
            key: "land.default".to_owned(),
            expected: A_STRING,
        });
    };
    LandMode::parse(mode).ok_or_else(|| ConfigError::InvalidValue {
        key: "land.default".to_owned(),
        reason: MUST_BE_AUTO_OR_MANUAL.to_owned(),
    })
}
