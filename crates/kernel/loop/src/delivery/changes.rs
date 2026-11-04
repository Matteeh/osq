//! Listing the active changes delivery visits.

use std::path::Path;

use osq_kernel_config::load_config;
use osq_kernel_storage::{ChangeEntry, Location};

use super::failure::ReactionFailure;
use crate::pass_input::listed_entries;

/// The active changes delivery visits, in listing order.
///
/// A config the project refuses, or a root whose git state cannot be read,
/// gives no changes.
///
/// Implements: rust-loop/delivered-changes
pub(crate) fn delivered_changes(root: &Path) -> Result<Vec<ChangeEntry>, ReactionFailure> {
    let Ok(config) = load_config(root) else {
        return Ok(Vec::new());
    };
    let entries = listed_entries(root, &config)
        .map_err(|error| ReactionFailure::new("delivery", "", "*", error.to_string()))?;
    Ok(entries
        .into_iter()
        .filter(|entry| entry.location == Location::Active)
        .collect())
}
