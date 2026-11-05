//! Corpus test: only the loop kernel depends directly on notify.
//!
//! It reads the live workspace's `Cargo.lock`, so it is a corpus test
//! (rust-core "Corpus tests"): it carries the corpus ignore, runs under
//! `scripts/verify-rust.sh`, and cargo-mutants leaves it out.

use osq_kernel_linter::workspace_direct_dependents;
use std::path::Path;

/// Covers: rust-loop/only-the-loop-depends-on-notify
#[test]
#[ignore = "corpus test: reads the workspace's Cargo.lock"]
fn only_the_loop_depends_on_notify() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three folders above crates/kernel/linter");
    let dependents = workspace_direct_dependents(root, "notify").expect("the workspace scans");
    assert_eq!(
        vec!["osq-kernel-loop".to_owned()],
        dependents,
        "direct notify dependents:\n{}",
        dependents.join("\n")
    );
}
