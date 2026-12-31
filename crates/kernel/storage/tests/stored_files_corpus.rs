//! Proves every tracked file of this repository's archived changes comes back.
//!
//! A corpus test (rust-core "Corpus tests"): it reads the live archive outside
//! this crate, so it carries the corpus ignore, runs under
//! `scripts/verify-rust.sh --run-ignored all`, and cargo-mutants leaves it out.
//! `tests/stored_files.rs` is its fast fixture counterpart.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_kernel_storage::stored_change_files;

/// The repository root, three folders above the storage manifest.
fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository root is three folders above crates/kernel/storage")
        .to_path_buf()
}

/// Lists the tracked files below `folder`, relative to it, with `git ls-files -z`.
fn tracked_files(folder: &Path) -> Vec<String> {
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(folder)
        .output()
        .expect("run git ls-files");
    assert!(
        output.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
        .map(|entry| String::from_utf8_lossy(entry).into_owned())
        .collect()
}

/// Proves every git-tracked file of every archived change comes back with its
/// bytes, except old `delivery.lock` files.
///
/// Covers: rust-storage/the-whole-archive-comes-back
#[ignore = "corpus test: reads the live archive"]
#[test]
fn whole_archive_comes_back() {
    let archive = repository_root().join("openspec/changes/archive");
    let tracked = tracked_files(&archive);
    assert!(
        tracked.len() > 10_000,
        "git listed only {} tracked files",
        tracked.len()
    );
    let changes: BTreeSet<String> = tracked
        .iter()
        .map(|path| {
            path.split('/')
                .next()
                .expect("a tracked path names a change")
                .to_owned()
        })
        .collect();
    let mut stored: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for change in &changes {
        let folder = archive.join(change);
        for file in stored_change_files(&folder).expect("read an archived change's files") {
            stored.insert(format!("{change}/{}", file.path), file.bytes);
        }
    }
    let mut missing = Vec::new();
    let mut mismatched = Vec::new();
    for path in &tracked {
        if path.ends_with("/.run/delivery.lock") {
            continue;
        }
        match stored.get(path) {
            None => missing.push(path.clone()),
            Some(bytes) => {
                let expected = fs::read(archive.join(path)).expect("read the tracked file");
                if *bytes != expected {
                    mismatched.push(path.clone());
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "{} tracked files did not come back:\n{}",
        missing.len(),
        missing.join("\n")
    );
    assert!(
        mismatched.is_empty(),
        "{} tracked files came back with other bytes:\n{}",
        mismatched.len(),
        mismatched.join("\n")
    );
}
