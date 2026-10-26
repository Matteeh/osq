//! Workspace mutant-skip scan tests.

use osq_kernel_linter::{MutantSkip, workspace_mutant_skips};
use std::fs;
use std::path::{Path, PathBuf};

/// Creates a fresh scratch workspace folder for one case.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("creates the scratch root");
    root
}

/// Writes a source file inside `root`, creating its folders.
fn write_source(root: &Path, relative: &str, source: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("creates the source folder");
    }
    fs::write(path, source).expect("writes the source");
}

/// Covers: rust-linter/skips-across-a-workspace
#[test]
fn skips_across_a_workspace() {
    let root = scratch("mutant-skips-workspace");
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/b\", \"crates/a\"]\n",
    )
    .expect("writes the manifest");
    write_source(
        &root,
        "crates/a/src/lib.rs",
        "#[mutants::skip]\nfn f() {}\n",
    );
    write_source(
        &root,
        "crates/a/tests/t.rs",
        "#[mutants::skip]\nfn t() {}\n",
    );
    write_source(
        &root,
        "crates/b/src/x/mod.rs",
        "// equivalent mutant: r.\n#[mutants::skip]\nfn g() {}\n",
    );
    let expected = vec![
        MutantSkip {
            file: "crates/b/src/x/mod.rs".to_owned(),
            line: 2,
            reason: Some("r.".to_owned()),
        },
        MutantSkip {
            file: "crates/a/src/lib.rs".to_owned(),
            line: 1,
            reason: None,
        },
    ];
    assert_eq!(
        expected,
        workspace_mutant_skips(&root).expect("the workspace scans")
    );
}
