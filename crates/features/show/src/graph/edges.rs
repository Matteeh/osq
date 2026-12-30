//! The edges of the graph document, ordered by their key bytes.
//!
//! Implements: rust-show/graph-document

use std::collections::BTreeMap;

use osq_kernel_storage::ChangeEntry;

use crate::document;
use crate::json::Value;
use crate::model;

use super::change::ProposalFields;

/// Builds the edge array of the changes, proposals and capabilities.
pub(super) fn array(
    entries: &[&ChangeEntry],
    fields: &[ProposalFields],
    capabilities: &[String],
) -> Value {
    let folders: Vec<(String, Option<f64>)> = entries
        .iter()
        .map(|entry| (entry.folder.clone(), document::numeric_id(&entry.folder)))
        .collect();
    let mut edges: BTreeMap<String, Value> = BTreeMap::new();
    for (entry, proposal) in entries.iter().zip(fields) {
        for dependency in &proposal.depends_on {
            if let Some(target) = resolve_dependency(dependency, &folders) {
                add(&mut edges, "depends_on", &entry.folder, &target);
            }
        }
        for capability in &proposal.reads {
            if capabilities.iter().any(|id| id == capability) {
                add(&mut edges, "reads", &entry.folder, capability);
            }
        }
        for capability in model::written_capabilities(&entry.path) {
            add(&mut edges, "writes", &entry.folder, &capability);
        }
    }
    Value::Array(edges.into_values().collect())
}

/// The one folder a dependency names by folder or number, if unique.
fn resolve_dependency(dependency: &str, folders: &[(String, Option<f64>)]) -> Option<String> {
    let number = dependency_number(dependency);
    let matches: Vec<&str> = folders
        .iter()
        .filter(|(folder, id)| folder == dependency || (number.is_some() && number == *id))
        .map(|(folder, _)| folder.as_str())
        .collect();
    (matches.len() == 1).then(|| matches[0].to_owned())
}

/// A dependency's number when it is all ASCII digits.
fn dependency_number(text: &str) -> Option<f64> {
    if !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let number: u128 = text.parse().ok()?;
    number.to_string().parse().ok()
}

/// Adds one edge under its key unless an equal key is already present.
fn add(edges: &mut BTreeMap<String, Value>, kind: &str, from: &str, to: &str) {
    let key = format!("{kind}:{from}->{to}");
    edges.entry(key.clone()).or_insert_with(|| {
        Value::object(vec![
            ("key", Value::string(key)),
            ("kind", Value::string(kind)),
            ("from", Value::string(from)),
            ("to", Value::string(to)),
        ])
    });
}
