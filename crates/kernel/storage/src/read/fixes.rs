//! Reading the change ids a change folder names in its proposal's `fixes`.
//!
//! Implements: rust-storage/change-fixes
//! Implements: rust-storage/remembered-records

use std::path::Path;

use osq_kernel_specs::{FileMemo, parse_proposal};

/// Memoised fixes ids, keyed by proposal or spec path.
static FIXES: FileMemo<Vec<String>> = FileMemo::new();

/// Reads a change folder's `fixes` ids, in order.
///
/// Implements: rust-storage/change-fixes
#[must_use]
pub fn read_change_fixes(folder: &Path) -> Vec<String> {
    let proposal = folder.join("proposal.md");
    let path = if proposal.exists() {
        proposal
    } else {
        folder.join("spec.md")
    };
    FIXES
        .read(&path, |text| {
            parse_proposal(text).map_or_else(|_| Vec::new(), |parsed| parsed.fixes)
        })
        .unwrap_or_default()
}
