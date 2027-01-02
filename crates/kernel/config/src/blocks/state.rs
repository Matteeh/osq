//! The `[state]` table: where the project's state lives.

use toml::{Table, Value};

use crate::error::ConfigError;

use super::value::{self, A_STRING};

/// The `state` keys `osq.toml` may hold, in reading order.
const KEYS: &[&str] = &["database", "keepBackups", "backupDir"];

/// The number of backups that stay when `osq.toml` does not say it.
const KEEP_BACKUPS: usize = 5;

/// The reason a `state.database` value is not a database id.
const MUST_BE_AN_ID: &str = "must hold only small letters, digits and hyphens";

/// The `[state]` settings `osq.toml` holds.
///
/// Implements: rust-config/state-settings
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateConfig {
    /// The id of the database that keeps the project's state, if any.
    pub database: Option<String>,
    /// The number of daily backups of the database to keep.
    pub keep_backups: usize,
    /// The folder for the backups, or none for a folder next to the database.
    /// A leading `~` is the home folder.
    pub backup_dir: Option<String>,
}

impl Default for StateConfig {
    /// Files keep the state, and backups of a database stay next to it.
    ///
    /// Implements: rust-config/state-settings
    fn default() -> Self {
        Self {
            database: None,
            keep_backups: KEEP_BACKUPS,
            backup_dir: None,
        }
    }
}

/// Reads `osq.toml`'s `[state]` table.
///
/// # Errors
///
/// Returns the first unknown key, wrong type or refused value in reading order.
///
/// Implements: rust-config/state-settings
pub(crate) fn read_state(table: &Table) -> Result<StateConfig, ConfigError> {
    value::check_keys(table, KEYS, "state")?;
    Ok(StateConfig {
        database: database(table)?,
        keep_backups: value::count(table, "state.keepBackups", KEEP_BACKUPS)?,
        backup_dir: value::non_empty_string(table, "state.backupDir")?,
    })
}

/// Reads `state.database`, absent when unset.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not a string and
/// `ConfigError::InvalidValue` when it is not a database id.
fn database(table: &Table) -> Result<Option<String>, ConfigError> {
    let Some(value) = table.get("database") else {
        return Ok(None);
    };
    let Value::String(id) = value else {
        return Err(ConfigError::WrongType {
            key: "state.database".to_owned(),
            expected: A_STRING,
        });
    };
    let valid = !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !valid {
        return Err(ConfigError::InvalidValue {
            key: "state.database".to_owned(),
            reason: MUST_BE_AN_ID.to_owned(),
        });
    }
    Ok(Some(id.clone()))
}
