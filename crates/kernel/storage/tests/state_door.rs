//! Proves only the files of the crate's own list name `std::fs`.

use std::fs;
use std::path::{Path, PathBuf};

/// The files that may name `std::fs`, each with its reason.
const EXPECTED: [(&str, &str); 29] = [
    ("files.rs", "osq's state"),
    ("files/backup.rs", "copies of the database"),
    ("files/database.rs", "the database file"),
    ("model/labels.rs", "the read model's own files"),
    ("model/mod.rs", "the read model's own files"),
    ("model/replace.rs", "the read model's own files"),
    ("query.rs", "the read model's own files"),
    ("model/stamps.rs", "when files changed"),
    ("plan_files.rs", "plan files"),
    ("read/coverage.rs", "plan files"),
    ("read/land.rs", "plan files"),
    ("read/now.rs", "plan files"),
    ("read/seal.rs", "plan files"),
    ("read/snapshot/folder.rs", "plan files"),
    ("read/snapshot/specs.rs", "plan files"),
    ("read/snapshot/steps.rs", "plan files"),
    ("read/task_history/sizes.rs", "plan files"),
    ("state/export.rs", "plan files"),
    (
        "read/listing.rs",
        "the change folders, and where a project or tree is",
    ),
    (
        "read/pending.rs",
        "the change folders, and where a project or tree is",
    ),
    (
        "read/trees.rs",
        "the change folders, and where a project or tree is",
    ),
    ("read/queue.rs", "the queue, and manual edits"),
    ("read/manual.rs", "the queue, and manual edits"),
    ("read/watch.rs", "the watcher's own record"),
    ("scope.rs", "the project's source"),
    ("state/files.rs", "logs and the lock, which stay files"),
    ("state/import.rs", "the files it imports"),
    ("state/lock.rs", "logs and the lock, which stay files"),
    ("write.rs", "how a file is written"),
];

/// Collects the relative paths under `dir` that name `std::fs`.
fn collect(dir: &Path, root: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(dir).expect("list a source folder") {
        let entry = entry.expect("read a source entry");
        let path = entry.path();
        if entry.file_type().expect("read a source file type").is_dir() {
            collect(&path, root, found);
            continue;
        }
        let text = fs::read_to_string(&path).expect("read a source file");
        if text.lines().any(|line| line.contains("std::fs")) {
            let relative = path
                .strip_prefix(root)
                .expect("a source path under the crate root")
                .to_string_lossy()
                .replace('\\', "/");
            found.push(relative);
        }
    }
}

/// Proves the source files naming `std::fs` are exactly the listed files, each
/// with a reason.
///
/// Covers: rust-storage/files-that-reach-the-disk
#[test]
fn files_that_reach_the_disk() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    collect(&root, &root, &mut found);
    found.sort();

    let mut expected: Vec<(&str, &str)> = EXPECTED.to_vec();
    expected.sort_by_key(|(path, _)| *path);
    let found_paths: Vec<&str> = found.iter().map(String::as_str).collect();
    let expected_paths: Vec<&str> = expected.iter().map(|(path, _)| *path).collect();
    assert_eq!(
        found_paths, expected_paths,
        "the source files that name std::fs"
    );
    for (path, reason) in expected {
        assert!(
            !reason.trim().is_empty(),
            "{path} has no reason for naming std::fs"
        );
    }
}
