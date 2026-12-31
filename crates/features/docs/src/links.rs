//! The links document: which parts of the software use which other parts.
//!
//! Implements: rust-docs/links-operation

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use osq_kernel_linter::{ScanError, workspace_member_uses};
use osq_kernel_specs::{CapabilityOwnership, owner_capabilities, read_capability_ownership};
use serde_json::{Value, json};

/// Builds the `links` document of one root, by capability name.
///
/// A project without a Rust workspace has no parts here, because osq reads uses
/// from `Cargo.lock` only.
///
/// # Errors
///
/// Returns the `ScanError` of a workspace whose manifests or lock do not read.
///
/// Implements: rust-docs/links-operation
pub(crate) fn document(root: &Path) -> Result<Value, ScanError> {
    if !root.join("Cargo.toml").is_file() {
        return Ok(json!({ "parts": [] }));
    }
    let owners = read_capability_ownership(&root.join("openspec").join("specs"));
    let mut parts: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for member in workspace_member_uses(root)? {
        let used: Vec<String> = member
            .uses
            .iter()
            .flat_map(|folder| owners_of(&owners, folder))
            .collect();
        for owner in owners_of(&owners, &member.member) {
            let others = used.iter().filter(|name| **name != owner).cloned();
            parts.entry(owner.clone()).or_default().extend(others);
        }
    }
    let parts: Vec<Value> = parts
        .iter()
        .map(|(name, uses)| json!({ "name": name, "uses": uses }))
        .collect();
    Ok(json!({ "parts": parts }))
}

/// The capabilities that own a workspace member, by its manifest.
fn owners_of(owners: &[CapabilityOwnership], member: &str) -> Vec<String> {
    owner_capabilities(owners, &format!("{member}/Cargo.toml"))
}
