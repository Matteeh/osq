//! The agents opencode needs for osq, written when the config names opencode.

use std::path::Path;

use osq_core::{AGENTS_BLOCK, FeatureError, replace_managed_block};
use osq_kernel_config::{Config, Harness};

use crate::files::{read_text, write_file, write_or_refresh};
use crate::result::Scaffold;
use crate::templates::{OPENCODE_CODER, OPENCODE_PLANNER};

/// The path of opencode's agent for tasks.
const CODER_PATH: &str = ".opencode/agent/osq-coder.md";
/// The path of opencode's agent for plans.
const PLANNER_PATH: &str = ".opencode/agent/osq-planner.md";

/// Writes both agents when opencode builds or plans, and keeps their rules:
/// only the managed block of an agent that exists is refreshed.
///
/// # Errors
///
/// Returns a `Failed` init error when a file cannot be written.
///
/// Implements: rust-init/init-opencode-agents
pub(crate) fn write_agents(
    root: &Path,
    config: &Config,
    result: &mut Scaffold,
) -> Result<(), FeatureError> {
    if config.executor.harness != Harness::Opencode && config.planner.harness != Harness::Opencode {
        return Ok(());
    }
    let path = root.join(CODER_PATH);
    if let Some(current) = read_text(&path) {
        write_file(&path, &replace_managed_block(&current, AGENTS_BLOCK))?;
    }
    let coder = format!("{OPENCODE_CODER}\n{AGENTS_BLOCK}\n");
    write_or_refresh(root, CODER_PATH, &coder, false, result)?;
    write_or_refresh(root, PLANNER_PATH, OPENCODE_PLANNER, false, result)
}
