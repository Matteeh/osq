//! Corpus test: this repository's Rust crates below the server reach no async runtime.
//!
//! It reads the live workspace's `Cargo.lock`, so it is a corpus test
//! (rust-core "Corpus tests"): it carries the corpus ignore, runs under
//! `scripts/verify-rust.sh`, and cargo-mutants leaves it out.

use osq_kernel_linter::workspace_async_runtimes;
use std::path::Path;

/// Covers: rust-linter/the-workspace-has-no-async-runtime-below-the-server
#[test]
#[ignore = "corpus test: reads the workspace's Cargo.lock"]
fn workspace_has_no_async_runtime_below_the_server() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three folders above crates/kernel/linter");
    let dependencies = workspace_async_runtimes(root).expect("the workspace scans");
    let found: Vec<String> = dependencies
        .iter()
        .map(|dependency| format!("{}: {}", dependency.member, dependency.path.join(" -> ")))
        .collect();
    assert!(
        found.is_empty(),
        "async runtime dependencies:\n{}",
        found.join("\n")
    );
}
