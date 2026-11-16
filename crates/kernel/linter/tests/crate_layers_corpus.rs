//! Corpus test: this repository's Rust crates keep their layers and inherited lints.
//!
//! It reads the live workspace's `Cargo.lock` and manifests, so it is a corpus
//! test (rust-core "Corpus tests"): it carries the corpus ignore, runs under
//! `scripts/verify-rust.sh`, and cargo-mutants leaves it out.

use osq_kernel_linter::workspace_crate_layers;
use std::path::Path;

/// Covers: rust-linter/the-workspace-keeps-its-layers-and-lints
#[test]
#[ignore = "corpus test: reads the workspace's Cargo.lock and manifests"]
fn workspace_keeps_its_layers_and_lints() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three folders above crates/kernel/linter");
    let findings = workspace_crate_layers(root).expect("the workspace scans");
    let found: Vec<String> = findings.iter().map(ToString::to_string).collect();
    assert!(
        found.is_empty(),
        "crate layer findings:\n{}",
        found.join("\n")
    );
}
