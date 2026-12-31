//! The `setup` operation: what runs on each step of the loop today.
//!
//! Implements: rust-doctor/setup-operation

use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_config::load_config;
use serde_json::{Value, json};

mod build;
mod part;
mod plan;
mod ship;

/// Builds the `setup` document of one root, in the order the work goes.
///
/// # Errors
///
/// Returns a failed error for an `osq.toml` that cannot be read.
///
/// Implements: rust-doctor/setup-operation
pub(crate) fn document(root: &Path) -> Result<Value, FeatureError> {
    let config =
        load_config(root).map_err(|error| FeatureError::failed("setup", error.to_string()))?;
    let parts: Vec<Value> = [
        plan::parts(&config),
        build::parts(&config),
        ship::parts(&config),
    ]
    .concat()
    .iter()
    .map(part::Part::json)
    .collect();
    Ok(json!({ "parts": parts }))
}
