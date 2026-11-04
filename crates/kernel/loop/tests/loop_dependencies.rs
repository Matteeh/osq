//! Proves the loop kernel depends on no feature crate.

use std::fs;
use std::path::Path;

/// The manifest's entries of one dependency table, or none without the table.
fn entries(manifest: &str, table: &str) -> Option<Vec<String>> {
    let header = format!("[{table}]");
    let mut inside = false;
    let mut found = false;
    let mut entries = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == header;
            found |= inside;
            continue;
        }
        if !inside || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let name = line
            .split_once('=')
            .map_or(line, |(name, _)| name)
            .trim()
            .to_owned();
        entries.push(name);
    }
    found.then_some(entries)
}

/// Proves the loop's manifest names no feature crate as a dependency.
///
/// Covers: rust-loop/loop-crate-depends-on-no-feature
#[test]
fn loop_crate_depends_on_no_feature() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let text = fs::read_to_string(manifest).expect("the loop manifest is read");
    let dependencies = entries(&text, "dependencies").expect("the manifest has [dependencies]");

    for entry in entries(&text, "dev-dependencies").unwrap_or_default() {
        assert!(
            !entry.starts_with("osq-feature-"),
            "dev-dependency {entry} is a feature crate"
        );
    }
    assert!(!dependencies.is_empty(), "[dependencies] has entries");
    for entry in dependencies {
        assert!(
            !entry.starts_with("osq-feature-"),
            "dependency {entry} is a feature crate"
        );
    }
}
