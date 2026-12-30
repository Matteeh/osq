//! The models of a change folder's planning sessions that recorded tokens.
//!
//! Implements: rust-storage/planning-token-models

use std::path::Path;

/// The models of the planning sessions that recorded tokens, each once.
///
/// Implements: rust-storage/planning-token-models
#[must_use]
pub fn planning_token_models(folder: &Path) -> Vec<String> {
    super::planning_sessions::recorded_models(folder)
}
