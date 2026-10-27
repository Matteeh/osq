//! Corpus test: this repository's Rust tests start no child that never ends.
//!
//! It reads every crate of the live workspace, so it is a corpus test
//! (rust-core "Corpus tests"): it carries the corpus ignore, runs under
//! `scripts/verify-rust.sh`, and cargo-mutants leaves it out.

use osq_kernel_linter::workspace_unbounded_children;
use std::path::Path;

/// Covers: rust-linter/workspace-test-children-end
#[test]
#[ignore = "corpus test: reads every crate of the workspace"]
fn workspace_test_children_end() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three folders above crates/kernel/linter");
    let children = workspace_unbounded_children(root).expect("the workspace scans");
    let found: Vec<String> = children
        .iter()
        .map(|child| format!("{}:{}: {}", child.file, child.line, child.form))
        .collect();
    assert!(
        found.is_empty(),
        "unbounded test children:\n{}",
        found.join("\n")
    );
}
