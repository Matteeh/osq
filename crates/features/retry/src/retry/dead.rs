//! The retry feature's reaction to a `dead` event.

mod provider;
mod stream;
mod stuck;

use std::fs;
use std::path::Path;

use osq_core::event::FailureReason;
use osq_core::{Envelope, Event, FeatureError};
use osq_kernel_config::load_config;
use osq_kernel_specs::parse_frontmatter;

use super::text;

/// Every reason an automatic retry may spend its budget on.
const ELIGIBLE: [&str; 12] = [
    "verify_red",
    "change_verify_red",
    "undeclared_test_change",
    "verify_path_missing",
    "denied_dependency",
    "vcs_violation",
    "scope_violation",
    "own_folder_path",
    "no_result",
    "crashed",
    "timeout",
    "provider_unavailable",
];

/// Retries an eligible dead task by itself, within its budget.
///
/// # Errors
///
/// Returns the config error, refusal or write error that stops the decision.
///
/// Implements: rust-retry/dead-reaction
/// Implements: rust-retry/provider-retry
pub(crate) fn run(root: &Path, change: &Path, envelope: &Envelope) -> Result<(), FeatureError> {
    let Event::Dead(dead) = &envelope.event else {
        return Ok(());
    };
    let config = load_config(root).map_err(|error| text::failed(error.to_string()))?;
    if config.gates.auto_retries == 0 {
        return Ok(());
    }
    let marker_path = change
        .join(".run")
        .join("dead")
        .join(format!("{}.md", dead.task));
    if !marker_path.is_file() {
        return Ok(());
    }
    let Ok(marker) = fs::read_to_string(&marker_path) else {
        return Ok(());
    };
    let Some(reason) = marker_reason(&marker) else {
        return Ok(());
    };
    if !ELIGIBLE.contains(&reason.as_str()) {
        return Ok(());
    }
    let stream = stream::Stream::read(change, &dead.task);
    let cutoff = stream.cutoff(change);
    if reason == FailureReason::ProviderUnavailable.as_str() {
        if !provider::may_retry(&stream, cutoff.as_deref(), &config.gates) {
            return Ok(());
        }
        provider::hold(change, &dead.task, &envelope.timestamp, &config.gates)?;
    } else {
        if stuck::mark(change, &dead.task, &marker)? {
            return Ok(());
        }
        if stream.automatic(cutoff.as_deref()) >= config.gates.auto_retries {
            return Ok(());
        }
    }
    let folder_name = change.file_name().unwrap_or_default().to_string_lossy();
    let tree = change.ancestors().nth(3).unwrap_or(change);
    super::finish(root, tree, change, &folder_name, &dead.task, Some(true))?;
    Ok(())
}

/// The marker's frontmatter `reason` when it holds a string.
///
/// Implements: rust-retry/dead-reaction
fn marker_reason(marker: &str) -> Option<String> {
    let frontmatter = parse_frontmatter(marker).ok()?;
    frontmatter
        .data
        .iter()
        .find(|(name, _)| name.as_str() == Some("reason"))
        .and_then(|(_, value)| value.as_str())
        .map(str::to_owned)
}
