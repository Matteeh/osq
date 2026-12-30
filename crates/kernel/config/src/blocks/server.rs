//! The `[serve.server]` table and the project's name in the server's paths.

use std::path::Path;

use toml::{Table, Value};

use crate::error::ConfigError;

use super::value;

/// The `serve.server` keys `osq.toml` may hold, in reading order.
const KEYS: &[&str] = &["port", "name", "project"];

/// TypeScript's default for `serve.server.port`.
const DEFAULT_PORT: u16 = 4174;

/// The reason a `serve.server.port` value is outside 1 through 65535.
const MUST_BE_A_PORT: &str = "must be an integer from 1 through 65535";

/// The reason a `serve.server.project` value is not a project name.
const MUST_BE_A_PROJECT: &str = "must hold only letters, digits, '.', '_' and '-'";

/// The settings `osq.toml`'s `[serve.server]` table holds for `osq server`.
///
/// Implements: rust-config/server-settings
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    /// The loopback port the server listens on.
    pub port: u16,
    /// The server's name, or none for the machine's name.
    pub name: Option<String>,
    /// The project's name in the server's paths, or none for the root's name.
    pub project: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            name: None,
            project: None,
        }
    }
}

impl ServerConfig {
    /// The project's name in a server's paths for `root`.
    ///
    /// Gives the configured `project` when set, and otherwise the root's last
    /// part with every character other than an ASCII letter, a digit, `.`, `_`
    /// and `-` replaced by `-`, or `project` when the root has no last part.
    ///
    /// Implements: rust-config/server-settings
    #[must_use]
    pub fn project_name(&self, root: &Path) -> String {
        if let Some(project) = &self.project {
            return project.clone();
        }
        root.file_name().map_or_else(
            || "project".to_owned(),
            |part| {
                part.to_string_lossy()
                    .chars()
                    .map(|character| {
                        if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
                        {
                            character
                        } else {
                            '-'
                        }
                    })
                    .collect()
            },
        )
    }
}

/// Reads `osq.toml`'s `[serve.server]` table over its defaults.
///
/// # Errors
///
/// Returns the first unknown key, wrong type or refused value in reading order.
///
/// Implements: rust-config/server-settings
pub(crate) fn read_server(table: &Table) -> Result<ServerConfig, ConfigError> {
    value::check_keys(table, KEYS, "serve.server")?;
    Ok(ServerConfig {
        port: port(table)?,
        name: value::non_empty_string(table, "serve.server.name")?,
        project: project(table)?,
    })
}

/// Reads `serve.server.port`, defaulting to the server's loopback port.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not an integer and
/// `ConfigError::InvalidValue` when it is outside 1 through 65535.
fn port(table: &Table) -> Result<u16, ConfigError> {
    let Some(value) = table.get("port") else {
        return Ok(DEFAULT_PORT);
    };
    let Value::Integer(raw) = value else {
        return Err(ConfigError::WrongType {
            key: "serve.server.port".to_owned(),
            expected: value::AN_INTEGER,
        });
    };
    match u16::try_from(*raw) {
        Ok(port) if port >= 1 => Ok(port),
        _ => Err(out_of_range()),
    }
}

/// The `InvalidValue` a `serve.server.port` outside its range gives.
fn out_of_range() -> ConfigError {
    ConfigError::InvalidValue {
        key: "serve.server.port".to_owned(),
        reason: MUST_BE_A_PORT.to_owned(),
    }
}

/// Reads `serve.server.project`, absent when unset.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not a string and
/// `ConfigError::InvalidValue` when it is not a project name.
fn project(table: &Table) -> Result<Option<String>, ConfigError> {
    let Some(value) = table.get("project") else {
        return Ok(None);
    };
    let Value::String(project) = value else {
        return Err(ConfigError::WrongType {
            key: "serve.server.project".to_owned(),
            expected: value::A_STRING,
        });
    };
    if !is_project_name(project) {
        return Err(ConfigError::InvalidValue {
            key: "serve.server.project".to_owned(),
            reason: MUST_BE_A_PROJECT.to_owned(),
        });
    }
    Ok(Some(project.clone()))
}

/// Whether `project` holds only letters, digits, `.`, `_` and `-`, and is
/// neither `.` nor `..`.
fn is_project_name(project: &str) -> bool {
    !project.is_empty()
        && project != "."
        && project != ".."
        && project.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        })
}
