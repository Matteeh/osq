//! Corpus tests: the server keeps its layers and only it depends on transports.
//!
//! They read the live workspace's source and `Cargo.lock`, so they are corpus
//! tests (rust-core "Corpus tests"): they carry the corpus ignore, run under
//! `scripts/verify-rust.sh`, and cargo-mutants leaves them out.

use osq_kernel_linter::{workspace_direct_dependents, workspace_server_layers};
use std::path::Path;

/// Returns the repository root from the linter kernel crate.
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three folders above crates/kernel/linter")
}

/// Covers: rust-linter/the-server-keeps-its-layers
#[test]
#[ignore = "corpus test: reads the workspace's server source"]
fn server_keeps_its_layers() {
    let names = workspace_server_layers(root()).expect("the workspace scans");
    let found: Vec<String> = names.iter().map(ToString::to_string).collect();
    assert!(
        found.is_empty(),
        "server layer names:\n{}",
        found.join("\n")
    );
}

/// Covers: rust-linter/only-the-server-depends-on-a-transport
#[test]
#[ignore = "corpus test: reads the workspace's Cargo.lock"]
fn only_the_server_depends_on_a_transport() {
    let mut violations = Vec::new();
    for package in ["axum", "hyper", "rmcp", "tokio", "tower"] {
        let dependents = workspace_direct_dependents(root(), package).expect("the workspace scans");
        for member in dependents {
            if member != "osq-server" {
                violations.push(format!("{member} depends directly on {package}"));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "transport dependents outside osq-server:\n{}",
        violations.join("\n")
    );
}
