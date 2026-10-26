//! One `init` run: load the config, scaffold, and print the result.

use std::path::Path;

use osq_core::{FeatureError, Output};
use osq_kernel_config::load_config;

use crate::scaffold;

/// Runs `init` after its arguments were read.
///
/// # Errors
///
/// Returns a `Failed` init error for a config error and for every write that
/// fails.
///
/// Implements: rust-init/init-command
pub(crate) fn run(root: &Path, refresh: bool) -> Result<Output, FeatureError> {
    let config =
        load_config(root).map_err(|error| FeatureError::failed("init", error.to_string()))?;
    let result = scaffold::run(root, refresh, &config)?;
    Ok(Output::text(result.output()))
}
