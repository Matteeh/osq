//! The `[notices]` table and its defaults.

use osq_core::NoticeLimits;
use toml::{Table, Value};

use crate::error::ConfigError;

use super::value;

/// The `notices` keys `osq.toml` may hold, in reading order.
const KEYS: &[&str] = &[
    "maxShown",
    "maxTasks",
    "maxResolvedFiles",
    "quickTasks",
    "quickRequirements",
    "wideUses",
    "rulePaths",
];

/// The reason a `notices.rulePaths` value is not a list of scope patterns.
const MUST_BE_SCOPE_PATTERNS: &str = "must be a list of scope patterns";

/// Reads `osq.toml`'s `[notices]` table over its defaults.
///
/// # Errors
///
/// Returns the first unknown key, wrong type or refused value in reading order.
///
/// Implements: rust-config/notice-settings
pub(crate) fn read_notices(table: &Table) -> Result<NoticeLimits, ConfigError> {
    value::check_keys(table, KEYS, "notices")?;
    let defaults = NoticeLimits::default();
    Ok(NoticeLimits {
        max_shown: value::count(table, "notices.maxShown", defaults.max_shown)?,
        max_tasks: value::count(table, "notices.maxTasks", defaults.max_tasks)?,
        max_resolved_files: value::count(
            table,
            "notices.maxResolvedFiles",
            defaults.max_resolved_files,
        )?,
        quick_tasks: value::count(table, "notices.quickTasks", defaults.quick_tasks)?,
        quick_requirements: value::count(
            table,
            "notices.quickRequirements",
            defaults.quick_requirements,
        )?,
        wide_uses: value::count(table, "notices.wideUses", defaults.wide_uses)?,
        rule_paths: rule_paths(table)?,
    })
}

/// Reads `notices.rulePaths`, empty when unset.
///
/// # Errors
///
/// Returns `ConfigError::InvalidValue` for every value that is not an array
/// of strings that are not blank.
fn rule_paths(table: &Table) -> Result<Vec<String>, ConfigError> {
    let Some(value) = table.get("rulePaths") else {
        return Ok(Vec::new());
    };
    let Value::Array(entries) = value else {
        return Err(invalid_rule_paths());
    };
    entries
        .iter()
        .map(|entry| match entry {
            Value::String(path) if !path.trim().is_empty() => Ok(path.clone()),
            _ => Err(invalid_rule_paths()),
        })
        .collect()
}

/// The `InvalidValue` every faulty `notices.rulePaths` value reports.
fn invalid_rule_paths() -> ConfigError {
    ConfigError::InvalidValue {
        key: "notices.rulePaths".to_owned(),
        reason: MUST_BE_SCOPE_PATTERNS.to_owned(),
    }
}
