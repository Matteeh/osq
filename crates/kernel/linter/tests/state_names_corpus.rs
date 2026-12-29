//! Corpus test: this repository's Rust crates do not name osq's state in more files than accepted.
//!
//! It reads every crate of the live workspace, so it is a corpus test
//! (rust-core "Corpus tests"): it carries the corpus ignore, runs under
//! `scripts/verify-rust.sh`, and cargo-mutants leaves it out.

use osq_kernel_linter::{ACCEPTED_STATE_NAMES, state_name_growth, workspace_state_names};
use std::path::Path;

/// Covers: rust-linter/workspace-state-names-never-grow
#[test]
#[ignore = "corpus test: reads every crate of the workspace"]
fn workspace_state_names_never_grow() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three folders above crates/kernel/linter");
    let names = workspace_state_names(root).expect("the workspace scans");
    let growth = state_name_growth(&names, ACCEPTED_STATE_NAMES);
    let found: Vec<String> = growth
        .iter()
        .map(std::string::ToString::to_string)
        .collect();
    assert!(
        found.is_empty(),
        "crates name osq's state in more files than accepted:\n{}",
        found.join("\n")
    );
}
