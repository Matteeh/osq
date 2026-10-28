//! The CLI reference document, built from the features' own command data.

use osq_core::Feature;
use serde_json::{Value, json};

/// Returns the reference document as one JSON object, without its newline.
///
/// Implements: rust-cli/cli-reference-json
pub(crate) fn json(features: &[Box<dyn Feature>]) -> String {
    let commands: Vec<Value> = features
        .iter()
        .flat_map(|feature| feature.commands())
        .map(|command| {
            let arguments: Vec<Value> = command
                .arguments
                .iter()
                .map(|argument| json!({"name": argument.name, "description": argument.description}))
                .collect();
            let options: Vec<Value> = command
                .options
                .iter()
                .map(|option| json!({"term": option.term, "description": option.description}))
                .collect();
            json!({
                "name": command.name,
                "summary": command.summary,
                "usage": command.usage,
                "group": command.group.title(),
                "arguments": arguments,
                "options": options,
            })
        })
        .collect();
    json!({"version": env!("CARGO_PKG_VERSION"), "commands": commands}).to_string()
}
