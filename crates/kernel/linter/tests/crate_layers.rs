//! Crate layer and inherited lint workspace scan tests.

use osq_kernel_linter::{ScanError, workspace_crate_layers};
use std::fs;
use std::path::{Path, PathBuf};

/// The fixture workspaces for the crate layer gate.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/crate-layers")
        .join(name)
}

/// Returns one fixture's findings as their display lines.
fn lines(name: &str) -> Vec<String> {
    workspace_crate_layers(&fixture(name))
        .expect("the fixture scans")
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Creates a fresh scratch workspace folder for one case.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("creates the scratch root");
    root
}

/// Writes a file under `root`, creating its folders.
fn write_file(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("creates the file's folder");
    }
    fs::write(path, text).expect("writes the file");
}

/// Asserts that an error names the file at `path`.
fn assert_names(error: &ScanError, path: &Path) {
    match error {
        ScanError::Read { path: actual, .. }
        | ScanError::Parse { path: actual, .. }
        | ScanError::Manifest { path: actual, .. } => assert_eq!(path, actual, "{error}"),
    }
}

/// Covers: rust-linter/crate-layers-in-fixture-workspaces
#[test]
fn fixture_workspaces_report_layer_breaks() {
    let rows = [
        ("clean", Vec::<String>::new()),
        (
            "feature-on-feature",
            vec!["osq-feature-run (feature) depends on osq-feature-land (feature)".to_owned()],
        ),
        (
            "upward",
            vec![
                "osq-core (core) depends on osq-kernel-vcs (kernel)".to_owned(),
                "osq-feature-run (feature) depends on osq-cli (app)".to_owned(),
                "osq-kernel-vcs (kernel) depends on osq-cli (app)".to_owned(),
                "osq-kernel-vcs (kernel) depends on osq-feature-run (feature)".to_owned(),
                "osq-server (app) depends on osq-cli (app)".to_owned(),
            ],
        ),
        (
            "no-layer",
            vec![
                "osq-gen: tools/gen is under no layer folder".to_owned(),
                "osq-gen: Cargo.toml does not inherit the workspace lints".to_owned(),
            ],
        ),
    ];
    for (name, expected) in rows {
        assert_eq!(expected, lines(name), "fixture {name}");
    }
}

/// Covers: rust-linter/inherited-lints-in-a-fixture-workspace
#[test]
fn inherited_lints_fixture_reports_findings() {
    let expected = vec![
        "osq-cli: Cargo.toml does not inherit the workspace lints".to_owned(),
        "osq-core: Cargo.toml does not inherit the workspace lints".to_owned(),
        "osq-kernel-specs: Cargo.toml does not inherit the workspace lints".to_owned(),
        "osq-kernel-storage: Cargo.toml does not inherit the workspace lints".to_owned(),
        "osq-kernel-vcs: Cargo.toml does not inherit the workspace lints".to_owned(),
    ];
    assert_eq!(expected, lines("lints"));
}

/// Covers: rust-linter/crate-layers-in-fixture-workspaces
#[test]
fn missing_lock_names_the_file() {
    let error = workspace_crate_layers(&fixture("no-lock")).expect_err("the fixture has no lock");
    assert_names(&error, &fixture("no-lock").join("Cargo.lock"));
}

/// Covers: rust-linter/crate-layers-in-fixture-workspaces
#[test]
fn missing_member_manifest_names_the_file() {
    let root = scratch("crate-layers-member");
    write_file(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/core\"]\n",
    );
    write_file(&root, "Cargo.lock", "version = 4\n");
    let error = workspace_crate_layers(&root).expect_err("the member manifest is missing");
    assert_names(&error, &root.join("crates/core/Cargo.toml"));
}

/// Covers: rust-linter/inherited-lints-in-a-fixture-workspace
#[test]
fn lint_keys_outside_the_top_level_do_not_inherit() {
    let root = scratch("crate-layers-lint-keys");
    write_file(
        &root,
        "Cargo.toml",
        concat!(
            "[workspace]\n",
            "members = [\"crates/core\", \"crates/kernel/vcs\", \"crates/apps/cli\"]\n",
        ),
    );
    write_file(
        &root,
        "Cargo.lock",
        concat!(
            "version = 4\n\n",
            "[[package]]\nname = \"osq-cli\"\nversion = \"0.0.0\"\n\n",
            "[[package]]\nname = \"osq-core\"\nversion = \"0.0.0\"\n\n",
            "[[package]]\nname = \"osq-kernel-vcs\"\nversion = \"0.0.0\"\n",
        ),
    );
    write_file(
        &root,
        "crates/core/Cargo.toml",
        "# no lints here\n\n[package]\nname = \"osq-core\"\nversion = \"0.0.0\"\n",
    );
    write_file(
        &root,
        "crates/kernel/vcs/Cargo.toml",
        concat!(
            "[package]\nname = \"osq-kernel-vcs\"\nversion = \"0.0.0\"\n\n",
            "[dependencies]\nlints.workspace = true\n",
        ),
    );
    write_file(
        &root,
        "crates/apps/cli/Cargo.toml",
        concat!(
            "lints.workspace = false\n\n",
            "[package]\nname = \"osq-cli\"\nversion = \"0.0.0\"\n",
        ),
    );
    let expected = vec![
        "osq-cli: Cargo.toml does not inherit the workspace lints".to_owned(),
        "osq-core: Cargo.toml does not inherit the workspace lints".to_owned(),
        "osq-kernel-vcs: Cargo.toml does not inherit the workspace lints".to_owned(),
    ];
    let found: Vec<String> = workspace_crate_layers(&root)
        .expect("the scratch workspace scans")
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(expected, found);
}
