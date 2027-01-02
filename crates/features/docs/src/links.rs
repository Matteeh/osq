//! The links document: which parts of the software use which other parts.
//!
//! Implements: rust-docs/links-operation

use std::path::Path;

use osq_kernel_linter::{ScanError, part_uses};
use serde_json::{Value, json};

/// Builds the `links` document of one root, by capability name.
///
/// # Errors
///
/// Returns the `ScanError` of a workspace whose manifests or lock do not read.
///
/// Implements: rust-docs/links-operation
pub(crate) fn document(root: &Path) -> Result<Value, ScanError> {
    let parts: Vec<Value> = part_uses(root)?
        .iter()
        .map(|(name, uses)| json!({ "name": name, "uses": uses }))
        .collect();
    Ok(json!({ "parts": parts }))
}
