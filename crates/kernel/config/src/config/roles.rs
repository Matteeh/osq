//! The roles step: executor, planner and validator.

use toml::Table;

use crate::error::ConfigError;
use crate::roles::{self, ExecutorConfig, PlannerConfig, ValidatorConfig};

use super::table::table_or;

/// The role settings `osq.toml` gives `Config`.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) struct RoleSettings {
    /// The harness and model that execute a task.
    pub(super) executor: ExecutorConfig,
    /// The harness, model and agent that plan a change.
    pub(super) planner: PlannerConfig,
    /// The validator's settings, absent when osq runs no validator.
    pub(super) validator: Option<ValidatorConfig>,
}

/// Reads `executor`, `planner` and `validator` in the config file's order.
///
/// # Errors
///
/// Returns the first wrong type or refused value among them.
///
/// Implements: rust-config/config-file
/// Implements: rust-config/config-reading-steps
pub(super) fn read_roles(table: &Table) -> Result<RoleSettings, ConfigError> {
    let executor = table_or(
        table,
        "executor",
        roles::executor::read_executor,
        ExecutorConfig::default,
    )?;
    let planner = table_or(table, "planner", roles::planner::read_planner, || {
        PlannerConfig::following(&executor)
    })?;
    let validator = table_or(
        table,
        "validator",
        |inner| roles::validator::read_validator(inner).map(Some),
        || None,
    )?;
    Ok(RoleSettings {
        executor,
        planner,
        validator,
    })
}
