//! Crate layer scan tests for the server's place in the workspace.

use osq_kernel_linter::workspace_crate_layers;
use std::fs;
use std::path::{Path, PathBuf};

/// Returns the fixture workspace at `tests/fixtures/crate-layers/server`.
fn server_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/crate-layers/server")
}

/// Returns one workspace's findings as their display lines.
fn lines(root: &Path) -> Vec<String> {
    workspace_crate_layers(root)
        .expect("the workspace scans")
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

/// Writes a member manifest that inherits the workspace lints.
fn write_manifest(root: &Path, member: &str, package: &str) {
    write_file(
        root,
        &format!("{member}/Cargo.toml"),
        &format!(
            "[package]\nname = \"{package}\"\nversion = \"0.0.0\"\n\n[lints]\nworkspace = true\n"
        ),
    );
}

/// Covers: rust-linter/the-server-in-the-crate-layers
#[test]
fn server_fixture_reports_layer_breaks() {
    let expected = vec![
        "osq-desk (app) depends on osq-server (app)".to_owned(),
        "osq-server (app) depends on osq-feature-run (feature)".to_owned(),
    ];
    assert_eq!(expected, lines(&server_fixture()));
}

/// Covers: rust-linter/the-server-in-the-crate-layers
#[test]
fn server_place_follows_the_member_path_not_the_package_name() {
    let root = scratch("crate-layers-server-paths");
    write_file(
        &root,
        "Cargo.toml",
        concat!(
            "[workspace]\n",
            "members = [\n",
            "    \"crates/features/run\",\n",
            "    \"crates/apps/server\",\n",
            "    \"crates/apps/other\",\n",
            "    \"crates/apps/desk\",\n",
            "    \"crates/apps/cli\",\n",
            "]\n",
        ),
    );
    write_file(
        &root,
        "Cargo.lock",
        concat!(
            "version = 4\n\n",
            "[[package]]\nname = \"osq-cli\"\nversion = \"0.0.0\"\n",
            "dependencies = [\"osq-desk\", \"osq-server\"]\n\n",
            "[[package]]\nname = \"osq-desk\"\nversion = \"0.0.0\"\n\n",
            "[[package]]\nname = \"osq-feature-run\"\nversion = \"0.0.0\"\n\n",
            "[[package]]\nname = \"osq-renamed\"\nversion = \"0.0.0\"\n",
            "dependencies = [\"osq-feature-run\"]\n\n",
            "[[package]]\nname = \"osq-server\"\nversion = \"0.0.0\"\n",
            "dependencies = [\"osq-feature-run\"]\n",
        ),
    );
    write_manifest(&root, "crates/features/run", "osq-feature-run");
    write_manifest(&root, "crates/apps/server", "osq-renamed");
    write_manifest(&root, "crates/apps/other", "osq-server");
    write_manifest(&root, "crates/apps/desk", "osq-desk");
    write_manifest(&root, "crates/apps/cli", "osq-cli");
    let expected = vec![
        "osq-cli (app) depends on osq-desk (app)".to_owned(),
        "osq-cli (app) depends on osq-server (app)".to_owned(),
        "osq-renamed (app) depends on osq-feature-run (feature)".to_owned(),
    ];
    assert_eq!(expected, lines(&root));
}
