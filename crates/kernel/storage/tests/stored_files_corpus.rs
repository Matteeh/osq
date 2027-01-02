//! Proves every tracked file of this repository's archived changes comes back.
//!
//! A corpus test (rust-core "Corpus tests"): it reads the archive copy outside
//! this crate, so it carries the corpus ignore, runs under
//! `scripts/verify-rust.sh --run-ignored all`, and cargo-mutants leaves it out.
//! `tests/stored_files.rs` is its fast fixture counterpart.

mod corpus_copy;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use corpus_copy::corpus_root;
use osq_kernel_storage::stored_change_files;

/// Every file under `folder`, relative to `root`, which are the files git had.
fn files_under(root: &Path, folder: &Path) -> Vec<String> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).expect("read a folder of the copy") {
        let path = entry.expect("read an entry").path();
        if path.is_dir() {
            files.extend(files_under(root, &path));
        } else {
            let inside = path.strip_prefix(root).expect("the path is in the copy");
            files.push(inside.to_string_lossy().into_owned());
        }
    }
    files
}

/// Proves every git-tracked file of every archived change comes back with its
/// bytes, except old `delivery.lock` files.
///
/// Covers: rust-storage/the-whole-archive-comes-back
#[ignore = "corpus test: reads the archive copy"]
#[test]
fn whole_archive_comes_back() {
    let archive = corpus_root().join("openspec/changes/archive");
    let tracked = files_under(&archive, &archive);
    assert!(
        tracked.len() > 10_000,
        "the copy holds only {} files",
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
