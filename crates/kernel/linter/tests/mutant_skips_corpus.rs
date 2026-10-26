//! Corpus test: every cargo-mutants skip in this repository gives a reason.
//!
//! It reads every crate of the live workspace, so it is a corpus test
//! (rust-core "Corpus tests"): it carries the corpus ignore, runs under
//! `scripts/verify-rust.sh`, and cargo-mutants leaves it out.

use osq_kernel_linter::workspace_mutant_skips;
use std::path::Path;

/// Covers: rust-linter/workspace-skips-carry-reasons
#[test]
#[ignore = "corpus test: reads every crate of the workspace"]
fn workspace_skips_carry_reasons() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three folders above crates/kernel/linter");
    let skips = workspace_mutant_skips(root).expect("the workspace scans");
    let unexplained: Vec<String> = skips
        .iter()
        .filter(|skip| skip.reason.is_none())
        .map(|skip| format!("{}:{}", skip.file, skip.line))
        .collect();
    assert!(
        unexplained.is_empty(),
        "mutant skips without a reason:\n{}",
        unexplained.join("\n")
    );
}
