//! Corpus test: only the storage kernel depends directly on rusqlite.
//!
//! It reads the live workspace's `Cargo.lock`, so it is a corpus test
//! (rust-core "Corpus tests"): it carries the corpus ignore, runs under
//! `scripts/verify-rust.sh`, and cargo-mutants leaves it out.

use osq_kernel_linter::workspace_direct_dependents;
use std::path::Path;

/// Covers: rust-storage/only-storage-depends-on-rusqlite
#[test]
#[ignore = "corpus test: reads the workspace's Cargo.lock"]
fn only_storage_depends_on_rusqlite() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three folders above crates/kernel/linter");
    let dependents = workspace_direct_dependents(root, "rusqlite").expect("the workspace scans");
    assert_eq!(
        vec!["osq-kernel-storage".to_owned()],
        dependents,
        "direct rusqlite dependents:\n{}",
        dependents.join("\n")
    );
}
