//! Proves the scan for files that name a capability.

use std::fs;
use std::path::{Path, PathBuf};

use osq_feature_capability::find_naming_files;

/// A fresh scratch project named for its test.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("parts_naming")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Writes one file, creating its folders.
fn write(root: &Path, relative: &str, bytes: &[u8]) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the file's folder is created");
    }
    fs::write(path, bytes).expect("the file is written");
}

/// Proves every row of "Files that name the capability".
///
/// Covers: rust-capability/files-that-name-the-capability
#[test]
fn files_that_name_the_capability() {
    let cases: [(&str, &[u8], bool); 11] = [
        ("tests/gadgets.test.ts", b"import \"gadgets\";", true),
        ("osq.config.ts", b"['gadgets']", true),
        ("NOTES.md", b"see gadgets-extra", false),
        ("a.txt", b"my_gadgets", false),
        ("b.txt", b"gadgets", true),
        ("c.bin", b"gadgets\0more", false),
        ("dist/x.js", b"gadgets", false),
        ("node_modules/m/x.js", b"gadgets", false),
        ("target/debug/x", b"gadgets", false),
        (".cache/x", b"gadgets", false),
        ("openspec/specs/gadgets/spec.md", b"gadgets", false),
    ];
    for (index, (file, text, listed)) in cases.into_iter().enumerate() {
        let root = scratch(&format!("file-{index}"));
        write(&root, file, text);
        let found = find_naming_files(&root, "gadgets");
        assert_eq!(found.contains(&file.to_string()), listed, "file: {file}");
        if listed {
            assert_eq!(found, vec![file.to_string()], "file: {file}");
        } else {
            assert!(found.is_empty(), "file: {file}, found: {found:?}");
        }
    }
}

/// Proves "Naming files are sorted".
///
/// Covers: rust-capability/naming-files-are-sorted
#[test]
fn naming_files_are_sorted() {
    let root = scratch("sorted");
    write(&root, "b.txt", b"gadgets");
    write(&root, "a/z.txt", b"gadgets");
    write(&root, "A.txt", b"gadgets");
    assert_eq!(
        find_naming_files(&root, "gadgets"),
        vec![
            "A.txt".to_string(),
            "a/z.txt".to_string(),
            "b.txt".to_string()
        ]
    );
}

/// Proves the scan never changes a file it reads.
///
/// Covers: rust-capability/files-that-name-the-capability
#[test]
fn naming_scan_leaves_files_alone() {
    let root = scratch("read-only");
    write(&root, "b.txt", b"gadgets\n");
    write(&root, "notes/skip.md", b"gadgets\n");
    let before = fs::read(root.join("b.txt")).expect("the file reads");
    let _ = find_naming_files(&root, "gadgets");
    let after = fs::read(root.join("b.txt")).expect("the file reads");
    assert_eq!(before, after);
    assert_eq!(
        fs::read(root.join("notes/skip.md")).expect("the file reads"),
        b"gadgets\n"
    );
}
