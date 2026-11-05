//! Scanning a workspace's `Cargo.lock` for the members that depend on a package.

use crate::async_runtimes::{LOCK, MANIFEST, member_package_name, parse_lock};
use crate::scan::ScanError;
use crate::workspace::{read_text, workspace_members};
use std::collections::BTreeSet;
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
