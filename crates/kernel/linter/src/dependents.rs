//! Scanning a workspace's `Cargo.lock` for the members that depend on a package.

use crate::async_runtimes::{LOCK, MANIFEST, member_package_name, parse_lock};
use crate::scan::ScanError;
use crate::workspace::{read_text, workspace_members};
use osq_kernel_specs::{CapabilityOwnership, owner_capabilities, read_capability_ownership};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Returns the name of every workspace member that directly depends on `package`.
///
/// A package reached only through another package does not count. The names
/// are sorted by package name.
///
/// # Errors
///
/// Returns `ScanError::Read` for a missing or unreadable manifest or lock, and
/// `ScanError::Manifest` for a member manifest without a package name.
///
/// Implements: rust-linter/direct-dependents
pub fn workspace_direct_dependents(root: &Path, package: &str) -> Result<Vec<String>, ScanError> {
    let members = workspace_members(root)?;
    let graph = parse_lock(&read_text(&root.join(LOCK))?);
    let mut dependents = BTreeSet::new();
    for member in members {
        let name = member_package_name(&root.join(&member).join(MANIFEST))?;
        let direct = graph.get(&name).is_some_and(|dependencies| {
            dependencies.iter().any(|dependency| dependency == package)
        });
        if direct {
            dependents.insert(name);
        }
    }
    Ok(dependents.into_iter().collect())
}

/// One workspace member and the other members it uses directly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberUses {
    /// The member's folder, as the workspace names it.
    pub member: String,
    /// The folders of the members it depends on, in manifest order.
    pub uses: Vec<String>,
}

/// Returns, for every member of the workspace at `root`, the members it uses.
///
/// A member that only its tests need counts as well, because `Cargo.lock` does
/// not tell the two apart.
///
/// # Errors
///
/// Returns `ScanError::Read` for a missing or unreadable manifest or lock, and
/// `ScanError::Manifest` for a member manifest without a package name.
///
/// Implements: rust-linter/member-uses
pub fn workspace_member_uses(root: &Path) -> Result<Vec<MemberUses>, ScanError> {
    let mut named = Vec::new();
    for member in workspace_members(root)? {
        let name = member_package_name(&root.join(&member).join(MANIFEST))?;
        named.push((member, name));
    }
    let graph = parse_lock(&read_text(&root.join(LOCK))?);
    Ok(named
        .iter()
        .map(|(member, name)| MemberUses {
            member: member.clone(),
            uses: named
                .iter()
                .filter(|(_, used)| graph.get(name).is_some_and(|names| names.contains(used)))
                .map(|(used, _)| used.clone())
                .collect(),
        })
        .collect())
}

/// Returns every capability that owns a workspace member, with the other
/// capabilities its own members use.
///
/// A root without a manifest has none, because uses are read from `Cargo.lock`
/// only.
///
/// # Errors
///
/// Returns the `ScanError` of `workspace_member_uses`.
///
/// Implements: rust-linter/part-uses
pub fn part_uses(root: &Path) -> Result<BTreeMap<String, BTreeSet<String>>, ScanError> {
    let mut parts: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    if !root.join(MANIFEST).is_file() {
        return Ok(parts);
    }
    let owners = read_capability_ownership(&root.join("openspec").join("specs"));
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
    Ok(parts)
}

/// The capabilities that own a workspace member, by its manifest.
fn owners_of(owners: &[CapabilityOwnership], member: &str) -> Vec<String> {
    owner_capabilities(owners, &format!("{member}/{MANIFEST}"))
}
