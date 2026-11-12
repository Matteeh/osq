//! Corpus test: the repository's own `osq.toml` loads with the config kernel.

use std::path::Path;

use osq_kernel_config::load_config;

/// Proves the repository's `osq.toml` exists, loads without an error and holds
/// `maxConcurrency = 3`.
///
/// Covers: rust-config/rust-reads-the-repository-s-file
#[ignore = "corpus test: reads the repository's osq.toml"]
#[test]
fn own_osq_toml_loads() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let file = root.join("osq.toml");
    assert!(file.is_file(), "{} is not a file", file.display());
    let config = load_config(&root).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    assert_eq!(config.max_concurrency, 3);
}
