//! The `[format]` table: each language's format command.

use std::collections::BTreeMap;

use osq_core::Language;
use toml::{Table, Value};

use crate::error::ConfigError;

use super::value::{self, A_STRING};

/// The reason a `[format]` command lacks the `{files}` placeholder.
const MUST_HOLD_FILES: &str = "must be a command containing {files}";

/// Each language's format command, keyed by the language it formats.
///
/// Implements: rust-config/format-settings
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FormatConfig {
    /// The trimmed command of each language whose command is set.
    commands: BTreeMap<Language, String>,
}

impl FormatConfig {
    /// The trimmed format command of `language`, or `None` when unset.
    ///
    /// Implements: rust-config/format-settings
    #[must_use]
    pub fn command(&self, language: Language) -> Option<&str> {
        self.commands.get(&language).map(String::as_str)
    }
}

/// Reads `osq.toml`'s `[format]` table.
///
/// # Errors
///
/// Returns the first unknown key, wrong type or refused value in reading order.
///
/// Implements: rust-config/format-settings
pub(crate) fn read_format(table: &Table) -> Result<FormatConfig, ConfigError> {
    let keys: Vec<&str> = Language::ALL.iter().map(|language| language.id()).collect();
    value::check_keys(table, &keys, "format")?;
    let mut commands = BTreeMap::new();
    for language in Language::ALL {
        if let Some(command) = read_command(table, language)? {
            commands.insert(language, command);
        }
    }
    Ok(FormatConfig { commands })
}

/// Reads one language's format command, trimmed and holding `{files}`.
///
/// # Errors
///
/// Returns `ConfigError::WrongType` when the value is not a string and
/// `ConfigError::InvalidValue` when it does not hold `{files}`.
///
/// Implements: rust-config/format-settings
fn read_command(table: &Table, language: Language) -> Result<Option<String>, ConfigError> {
    let key = format!("format.{}", language.id());
    let Some(value) = table.get(language.id()) else {
        return Ok(None);
    };
    let Value::String(raw) = value else {
        return Err(ConfigError::WrongType {
            key,
            expected: A_STRING,
        });
    };
    let command = raw.trim();
    if !command.contains("{files}") {
        return Err(ConfigError::InvalidValue {
            key,
            reason: MUST_HOLD_FILES.to_owned(),
        });
    }
    Ok(Some(command.to_owned()))
}
