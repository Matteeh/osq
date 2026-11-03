//! The shared table reader the config reading steps call.

use toml::Table;

use crate::blocks::value;
use crate::error::ConfigError;

/// Reads the table at `key` with `read`, or gives `default` when it is absent.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not a table, and
/// whatever `read` returns otherwise.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) fn table_or<T>(
    table: &Table,
    key: &str,
    read: impl FnOnce(&Table) -> Result<T, ConfigError>,
    default: impl FnOnce() -> T,
) -> Result<T, ConfigError> {
    match value::table(table, key)? {
        Some(inner) => read(inner),
        None => Ok(default()),
    }
}
