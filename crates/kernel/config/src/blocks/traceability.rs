//! The `[traceability]` table and its TypeScript defaults.

use toml::{Table, Value};

use crate::error::ConfigError;

use super::value::{self, A_STRING};

/// The `traceability` keys `osq.toml` may hold, in reading order.
const KEYS: &[&str] = &["capabilities", "mode", "focusedTests", "mutation"];

/// The `traceability.mutation` keys `osq.toml` may hold, in reading order.
const MUTATION_KEYS: &[&str] = &["command", "budgetSeconds"];

/// TypeScript's reason for a `capabilities` value that is neither `all` nor
/// a list of names.
const MUST_BE_ALL_OR_A_LIST: &str = "must be \"all\" or a list of capability names";

/// TypeScript's reason for a `mode` value outside the two modes.
const MUST_BE_A_MODE: &str = "must be one of: warn, require";

/// TypeScript's reason for a `focusedTests` command without the placeholder.
const MUST_HOLD_FILES: &str = "must be a command containing {files}";

/// TypeScript's reason for a mutation table without a command.
const COMMAND_IS_REQUIRED: &str = "is required";

/// TypeScript's default for `traceability.mutation.budgetSeconds`.
const DEFAULT_MUTATION_BUDGET_SECONDS: u64 = 300;

/// The capabilities the traceability rules cover, as `[traceability]` holds
/// them.
///
/// Implements: rust-config/traceability-settings
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceabilityCapabilities {
    /// Every capability is covered.
    All,
    /// Only the named capabilities are covered, in file order.
    Named(Vec<String>),
}

impl Default for TraceabilityCapabilities {
    fn default() -> Self {
        Self::Named(Vec::new())
    }
}

/// Whether a traceability finding warns or fails, as `[traceability]` holds it.
///
/// Implements: rust-config/traceability-settings
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TraceabilityMode {
    /// A finding is a warning.
    #[default]
    Warn,
    /// A finding is an error.
    Require,
}

/// The project's mutation command and its per-task wall-time budget.
///
/// Implements: rust-config/traceability-settings
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MutationConfig {
    /// The command that checks the task's touched lines.
    pub command: String,
    /// The seconds one task's mutation check may run.
    pub budget_seconds: u64,
}

/// The scenario traceability settings, as `[traceability]` holds them.
///
/// Implements: rust-config/traceability-settings
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TraceabilityConfig {
    /// The capabilities the traceability rules cover.
    pub capabilities: TraceabilityCapabilities,
    /// Whether a finding warns or fails.
    pub mode: TraceabilityMode,
    /// The focused test command, absent while unset.
    pub focused_tests: Option<String>,
    /// The mutation settings, absent while unset.
    pub mutation: Option<MutationConfig>,
}

impl TraceabilityConfig {
    /// The scope text the managed traceability blocks print, absent when none.
    ///
    /// Implements: rust-config/traceability-settings
    #[must_use]
    pub fn scope(&self) -> Option<String> {
        match &self.capabilities {
            TraceabilityCapabilities::All => Some("every capability".to_owned()),
            TraceabilityCapabilities::Named(names) if names.is_empty() => None,
            TraceabilityCapabilities::Named(names) => Some(names.join(", ")),
        }
    }
}

/// Reads `osq.toml`'s raw `traceability` value, absent while unset.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not a table and the
/// first unknown key, wrong type or refused value in reading order otherwise.
///
/// Implements: rust-config/traceability-settings
pub(crate) fn read_traceability(raw: Option<&Value>) -> Result<TraceabilityConfig, ConfigError> {
    let Some(raw) = raw else {
        return Ok(TraceabilityConfig::default());
    };
    let Value::Table(table) = raw else {
        return Err(ConfigError::WrongType {
            key: "traceability".to_owned(),
            expected: value::A_TABLE,
        });
    };
    value::check_keys(table, KEYS, "traceability")?;
    Ok(TraceabilityConfig {
        capabilities: read_capabilities(table.get("capabilities"))?,
        mode: read_mode(table.get("mode"))?,
        focused_tests: read_focused_tests(table)?,
        mutation: read_mutation(table)?,
    })
}

/// Reads the `capabilities` value, `all` or a list of names.
///
/// # Errors
///
/// Returns `ConfigError::InvalidValue` for every value outside those two.
fn read_capabilities(raw: Option<&Value>) -> Result<TraceabilityCapabilities, ConfigError> {
    match raw {
        None => Ok(TraceabilityCapabilities::default()),
        Some(Value::String(name)) if name == "all" => Ok(TraceabilityCapabilities::All),
        Some(Value::Array(entries)) => {
            let names = entries
                .iter()
                .map(|entry| match entry {
                    Value::String(name) => Ok(name.clone()),
                    _ => Err(invalid_capabilities()),
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(TraceabilityCapabilities::Named(names))
        }
        Some(_) => Err(invalid_capabilities()),
    }
}

/// The `InvalidValue` every faulty `capabilities` value reports.
fn invalid_capabilities() -> ConfigError {
    ConfigError::InvalidValue {
        key: "traceability.capabilities".to_owned(),
        reason: MUST_BE_ALL_OR_A_LIST.to_owned(),
    }
}

/// Reads the `mode` value, `warn` or `require`.
///
/// # Errors
///
/// Returns `ConfigError::InvalidValue` for every value outside those two.
fn read_mode(raw: Option<&Value>) -> Result<TraceabilityMode, ConfigError> {
    match raw {
        None => Ok(TraceabilityMode::Warn),
        Some(Value::String(mode)) if mode == "warn" => Ok(TraceabilityMode::Warn),
        Some(Value::String(mode)) if mode == "require" => Ok(TraceabilityMode::Require),
        Some(_) => Err(ConfigError::InvalidValue {
            key: "traceability.mode".to_owned(),
            reason: MUST_BE_A_MODE.to_owned(),
        }),
    }
}

/// Reads the optional `focusedTests` command, kept as written.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not a string and
/// `ConfigError::InvalidValue` when it lacks the `{files}` placeholder.
fn read_focused_tests(table: &Table) -> Result<Option<String>, ConfigError> {
    let Some(value) = table.get("focusedTests") else {
        return Ok(None);
    };
    let Value::String(command) = value else {
        return Err(ConfigError::WrongType {
            key: "traceability.focusedTests".to_owned(),
            expected: A_STRING,
        });
    };
    if !command.contains("{files}") {
        return Err(ConfigError::InvalidValue {
            key: "traceability.focusedTests".to_owned(),
            reason: MUST_HOLD_FILES.to_owned(),
        });
    }
    Ok(Some(command.clone()))
}

/// Reads the optional `[traceability.mutation]` table over its defaults.
///
/// # Errors
///
/// Returns the first unknown key, missing command, wrong type or refused value
/// in reading order.
fn read_mutation(table: &Table) -> Result<Option<MutationConfig>, ConfigError> {
    let Some(table) = value::table(table, "traceability.mutation")? else {
        return Ok(None);
    };
    value::check_keys(table, MUTATION_KEYS, "traceability.mutation")?;
    let command =
        value::non_empty_string(table, "traceability.mutation.command")?.ok_or_else(|| {
            ConfigError::InvalidValue {
                key: "traceability.mutation.command".to_owned(),
                reason: COMMAND_IS_REQUIRED.to_owned(),
            }
        })?;
    let budget_seconds = value::positive_integer(table, "traceability.mutation.budgetSeconds")?
        .unwrap_or(DEFAULT_MUTATION_BUDGET_SECONDS);
    Ok(Some(MutationConfig {
        command,
        budget_seconds,
    }))
}
