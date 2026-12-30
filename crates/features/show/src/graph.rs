//! Building the graph document for the server's graph page.
//!
//! Implements: rust-show/graph-document

mod activity;
mod capability;
mod change;
mod edges;

use std::cmp::Ordering;
use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_storage::ChangeEntry;

use crate::document;
use crate::facts::{self, Facts};
use crate::json::{Value, render};

/// Builds the graph document of one root.
///
/// # Errors
///
/// Returns [`FeatureError::failed`] when the config, git or a change's land
/// facts cannot be read.
///
/// Implements: rust-show/graph-operation
/// Implements: rust-show/graph-document
pub(crate) fn document(root: &Path) -> Result<serde_json::Value, FeatureError> {
    let facts = facts::read(root).map_err(as_graph_failure)?;
    let document = build(root, &facts)?;
    let text = render(&document);
    serde_json::from_str(&text).map_err(|error| FeatureError::failed("graph", error.to_string()))
}

/// Names a feature failure as the graph operation's.
pub(super) fn as_graph_failure(error: FeatureError) -> FeatureError {
    match error {
        FeatureError::Failed { message, .. } => FeatureError::failed("graph", message),
        other => other,
    }
}

/// Builds the document value from the project's facts.
fn build(root: &Path, facts: &Facts) -> Result<Value, FeatureError> {
    let (capabilities, ids) = capability::list(root);
    let entries = change_entries(facts);
    let fields: Vec<change::ProposalFields> = entries
        .iter()
        .map(|entry| change::proposal_fields(&entry.path))
        .collect();
    let landed = facts.landed_archived().map_err(as_graph_failure)?;
    let mut nodes = Vec::with_capacity(entries.len());
    for (entry, proposal) in entries.iter().zip(&fields) {
        nodes.push(change::node(facts, entry, &landed, proposal)?);
    }
    let edges = edges::array(&entries, &fields, &ids);
    Ok(Value::object(vec![
        ("capabilities", Value::Array(capabilities)),
        ("changes", Value::Array(nodes)),
        ("edges", edges),
    ]))
}

/// Every change folder with a proposal, in graph order.
pub(super) fn change_entries(facts: &Facts) -> Vec<&ChangeEntry> {
    let mut entries: Vec<&ChangeEntry> = facts
        .entries()
        .iter()
        .filter(|entry| entry.path.join("proposal.md").is_file())
        .collect();
    entries.sort_by(|left, right| compare_changes(left, right));
    entries
}

/// Orders changes by number, then name, without a number last.
fn compare_changes(left: &ChangeEntry, right: &ChangeEntry) -> Ordering {
    let left_id = document::numeric_id(&left.folder);
    let right_id = document::numeric_id(&right.folder);
    match (left_id, right_id) {
        (Some(a), Some(b)) => a
            .partial_cmp(&b)
            .unwrap_or(Ordering::Equal)
            .then_with(|| left.folder.cmp(&right.folder)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => left.folder.cmp(&right.folder),
    }
}
