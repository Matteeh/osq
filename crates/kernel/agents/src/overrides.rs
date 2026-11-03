//! Reading a change's recorded overrides for one gate agent.

use std::fs;
use std::path::Path;

use serde_json::Value;

/// One finding a human overrode, with the recorded reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Override {
    /// The overridden finding's id.
    pub finding: String,
    /// The human's trimmed reason.
    pub reason: String,
}

/// Reads a change's override record for one agent.
///
/// A missing or unreadable record gives no overrides. A line that is not one
/// JSON object with non-empty `finding` and `reason` strings is passed over.
///
/// Implements: rust-agents/finding-overrides
#[must_use]
pub fn read_overrides(path: &Path) -> Vec<Override> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines().filter_map(read_override).collect()
}

/// Reads one override line, or none when it is not such an object.
///
/// Implements: rust-agents/finding-overrides
fn read_override(line: &str) -> Option<Override> {
    let value: Value = serde_json::from_str(line).ok()?;
    let object = value.as_object()?;
    let finding = read_text(object.get("finding"))?;
    let reason = read_text(object.get("reason"))?;
    Some(Override { finding, reason })
}

/// A trimmed non-empty string value, or none.
///
/// Implements: rust-agents/finding-overrides
fn read_text(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}
