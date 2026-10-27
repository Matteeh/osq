//! Workspace scan tests for child commands that never end on their own.

use osq_kernel_linter::{ScanError, UnboundedChild, workspace_unbounded_children};
use std::fs;
use std::path::{Path, PathBuf};

/// The literal-true loop form.
const WHILE_TRUE: &str = concat!("while", " true");
/// The endless sleep form.
const SLEEP_INFINITY: &str = concat!("sleep", " infinity");

/// Creates a fresh scratch workspace folder for one case.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("creates the scratch root");
    root
}

/// Writes a file inside `root`, creating its folders.
fn write_file(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("creates the file's folder");
    }
    fs::write(path, text).expect("writes the file");
}

/// Builds a finding for a path at line 1.
fn finding(file: &str, form: &str) -> UnboundedChild {
    UnboundedChild {
        file: file.to_owned(),
        line: 1,
        form: form.to_owned(),
    }
}

/// Covers: rust-linter/test-children-across-a-workspace
#[test]
fn test_children_across_a_workspace() {
    let root = scratch("unbounded-children-workspace");
    write_file(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/b\", \"crates/a\"]\n",
    );
    write_file(
        &root,
        "crates/a/tests/t.rs",
        concat!("sleep", " infinity\n"),
    );
    write_file(
        &root,
        "crates/a/tests/fixtures/data.json",
        concat!("tail", " -f x\n"),
    );
    write_file(&root, "crates/a/src/lib.rs", concat!("// while", " :\n"));
    write_file(
        &root,
        "crates/b/tests/fixtures/bin/fake",
        concat!("#!/bin/sh\nwhile", " true; do :; done\n"),
    );
    write_file(&root, "crates/b/tests/ok.rs", concat!("sleep", " 2\n"));
    let expected = vec![
        UnboundedChild {
            file: "crates/b/tests/fixtures/bin/fake".to_owned(),
            line: 2,
            form: WHILE_TRUE.to_owned(),
        },
        finding("crates/a/tests/t.rs", SLEEP_INFINITY),
    ];
    assert_eq!(
        expected,
        workspace_unbounded_children(&root).expect("the workspace scans")
    );
}

/// Covers: rust-linter/test-children-across-a-workspace
#[test]
fn every_named_test_file_ending_is_scanned() {
    let root = scratch("unbounded-children-endings");
    write_file(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/one\"]\n",
    );
    for name in [
        "a.rs",
        "b.sh",
        "c.js",
        "d.mjs",
        "e.cjs",
        "f.ts",
        "bin/tool",
        "skip.json",
        "skip.tsx",
    ] {
        write_file(
            &root,
            &format!("crates/one/tests/{name}"),
            concat!("sleep", " infinity\n"),
        );
    }
    let expected: Vec<UnboundedChild> = [
        "crates/one/tests/a.rs",
        "crates/one/tests/b.sh",
        "crates/one/tests/bin/tool",
        "crates/one/tests/c.js",
        "crates/one/tests/d.mjs",
        "crates/one/tests/e.cjs",
        "crates/one/tests/f.ts",
    ]
    .into_iter()
    .map(|file| finding(file, SLEEP_INFINITY))
    .collect();
    assert_eq!(
        expected,
        workspace_unbounded_children(&root).expect("the workspace scans")
    );
}

/// Covers: rust-linter/test-children-across-a-workspace
#[test]
fn invalid_utf8_is_read_with_replacement() {
    let root = scratch("unbounded-children-invalid-utf8");
    write_file(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/one\"]\n",
    );
    let path = root.join("crates/one/tests/bad.sh");
    fs::create_dir_all(path.parent().expect("the file has a folder")).expect("creates the folder");
    let mut contents = concat!("sleep", " infinity\n").as_bytes().to_vec();
    contents.push(0xff);
    fs::write(&path, contents).expect("writes the file");
    let expected = vec![finding("crates/one/tests/bad.sh", SLEEP_INFINITY)];
    assert_eq!(
        expected,
        workspace_unbounded_children(&root).expect("the workspace scans")
    );
}

/// Covers: rust-linter/test-children-across-a-workspace
#[test]
fn a_manifest_without_members_is_an_error() {
    let root = scratch("unbounded-children-no-members");
    write_file(&root, "Cargo.toml", "[workspace]\nresolver = \"3\"\n");
    let error = workspace_unbounded_children(&root).expect_err("no members array");
    match error {
        ScanError::Manifest { path, .. } => assert_eq!(root.join("Cargo.toml"), path),
        other => panic!("expected a manifest error, got {other:?}"),
    }
}

/// Covers: rust-linter/test-children-across-a-workspace
#[cfg(unix)]
#[test]
fn an_unreadable_file_is_a_read_error() {
    let root = scratch("unbounded-children-unreadable");
    write_file(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/one\"]\n",
    );
    let path = root.join("crates/one/tests/missing.rs");
    fs::create_dir_all(path.parent().expect("the file has a folder")).expect("creates the folder");
    std::os::unix::fs::symlink(root.join("nowhere"), &path).expect("creates a broken link");
    let error = workspace_unbounded_children(&root).expect_err("the file cannot be read");
    match error {
        ScanError::Read { path: actual, .. } => assert_eq!(path, actual),
        other => panic!("expected a read error, got {other:?}"),
    }
}
