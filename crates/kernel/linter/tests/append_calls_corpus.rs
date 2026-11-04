//! Corpus test: this repository's Rust runtime appends only through the storage kernel.
//!
//! It reads every crate of the live workspace, so it is a corpus test
//! (rust-core "Corpus tests"): it carries the corpus ignore, runs under
//! `scripts/verify-rust.sh`, and cargo-mutants leaves it out.

use osq_kernel_linter::workspace_append_calls;
use std::path::Path;

/// Covers: rust-linter/workspace-appends-only-in-storage
#[test]
#[ignore = "corpus test: reads every crate of the workspace"]
fn workspace_appends_only_in_storage() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three folders above crates/kernel/linter");
    let calls = workspace_append_calls(root).expect("the workspace scans");
    let found: Vec<String> = calls
        .iter()
        .map(|call| format!("{}:{}", call.file, call.line))
        .collect();
    assert!(
        found.is_empty(),
        "runtime append calls outside the storage kernel:\n{}",
        found.join("\n")
    );
}
