//! The `[serve]` table and its defaults.

use std::time::Duration;

use toml::{Table, Value};

use crate::error::ConfigError;

use super::server::{self, ServerConfig};
use super::value;

/// The `serve` keys `osq.toml` may hold, in reading order.
const KEYS: &[&str] = &[
    "port",
    "allowedHosts",
    "maxCalls",
    "eventDebounceMs",
    "server",
];

/// TypeScript's default for `serve.port`.
const DEFAULT_PORT: u16 = 4173;

/// The default `serve.maxCalls`.
const DEFAULT_MAX_CALLS: u64 = 8;

/// The default `serve.eventDebounceMs`.
const DEFAULT_EVENT_DEBOUNCE_MILLIS: u64 = 100;

/// The reason a `serve.port` value is outside the range of a port.
const MUST_BE_A_PORT: &str = "must be an integer from 0 through 65535";

/// The reason a `serve.allowedHosts` entry is not a host name.
const MUST_BE_HOSTS: &str = "must hold only host names, each name or name:port";

/// The `expected` text for `serve.allowedHosts`.
const AN_ARRAY_OF_STRINGS: &str = "an array of strings";

/// The settings `osq.toml`'s `[serve]` table holds for the HTTP server.
///
/// Implements: rust-config/serve-settings
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServeConfig {
    /// The loopback port to listen on; 0 asks the system for a free port.
    pub port: u16,
    /// Host names besides loopback the server answers to, in file order.
    pub allowed_hosts: Vec<String>,
    /// How many calls into a feature may run at once.
    pub max_calls: u64,
    /// How long file changes are gathered into one event, in milliseconds.
    pub event_debounce: Duration,
    /// The settings `osq server` runs with.
    pub server: ServerConfig,
}

impl Default for ServeConfig {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            allowed_hosts: Vec::new(),
            max_calls: DEFAULT_MAX_CALLS,
            event_debounce: Duration::from_millis(DEFAULT_EVENT_DEBOUNCE_MILLIS),
            server: ServerConfig::default(),
        }
    }
}

/// Reads `osq.toml`'s `[serve]` table over its defaults.
///
/// # Errors
///
/// Returns the first unknown key, wrong type or refused value in reading order.
///
/// Implements: rust-config/serve-settings
pub(crate) fn read_serve(table: &Table) -> Result<ServeConfig, ConfigError> {
    value::check_keys(table, KEYS, "serve")?;
    let port = port(table)?;
    let allowed_hosts = allowed_hosts(table)?;
    let max_calls = value::positive_integer(table, "serve.maxCalls")?.unwrap_or(DEFAULT_MAX_CALLS);
    let event_debounce = value::non_negative_integer(table, "serve.eventDebounceMs")?.map_or(
        Duration::from_millis(DEFAULT_EVENT_DEBOUNCE_MILLIS),
        Duration::from_millis,
    );
    let server = match value::table(table, "serve.server")? {
        Some(inner) => server::read_server(inner)?,
        None => ServerConfig::default(),
    };
    Ok(ServeConfig {
        port,
        allowed_hosts,
        max_calls,
        event_debounce,
        server,
    })
}

/// Reads `serve.port`, defaulting to the loopback port.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not an integer and
/// `ConfigError::InvalidValue` when it is outside 0 through 65535.
fn port(table: &Table) -> Result<u16, ConfigError> {
    let Some(value) = table.get("port") else {
        return Ok(DEFAULT_PORT);
    };
    let Value::Integer(raw) = value else {
        return Err(ConfigError::WrongType {
            key: "serve.port".to_owned(),
            expected: value::AN_INTEGER,
        });
    };
    u16::try_from(*raw).map_err(|_| ConfigError::InvalidValue {
        key: "serve.port".to_owned(),
        reason: MUST_BE_A_PORT.to_owned(),
    })
}

/// Reads `serve.allowedHosts`, empty when unset.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not an array of strings
/// and `ConfigError::InvalidValue` for a host that holds whitespace or `/`.
fn allowed_hosts(table: &Table) -> Result<Vec<String>, ConfigError> {
    let Some(value) = table.get("allowedHosts") else {
        return Ok(Vec::new());
    };
    let Value::Array(entries) = value else {
        return Err(wrong_hosts_type());
    };
    entries.iter().map(host).collect()
}

/// Reads one host name from `serve.allowedHosts`.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the entry is not a string and
/// `ConfigError::InvalidValue` when it is empty, holds whitespace or `/`.
fn host(value: &Value) -> Result<String, ConfigError> {
    let Value::String(host) = value else {
        return Err(wrong_hosts_type());
    };
    if host.is_empty() || host.chars().any(|c| c.is_whitespace() || c == '/') {
        return Err(ConfigError::InvalidValue {
            key: "serve.allowedHosts".to_owned(),
            reason: MUST_BE_HOSTS.to_owned(),
        });
    }
    Ok(host.clone())
}

/// The `WrongType` a value other than an array of strings gives.
fn wrong_hosts_type() -> ConfigError {
    ConfigError::WrongType {
        key: "serve.allowedHosts".to_owned(),
        expected: AN_ARRAY_OF_STRINGS,
    }
}
