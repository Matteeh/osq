//! Async runtime workspace scan tests.

use osq_kernel_linter::{AsyncDependency, ScanError, workspace_async_runtimes};
use std::fs;
use std::path::{Path, PathBuf};

/// The fixture workspaces for the async runtime gate.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/async-runtime")
        .join(name)
}

/// Builds one expected dependency from a member and its path.
fn dependency(member: &str, path: &[&str]) -> AsyncDependency {
    AsyncDependency {
        member: member.to_owned(),
        path: path.iter().map(|name| (*name).to_owned()).collect(),
    }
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

/// Covers: rust-linter/async-runtimes-in-fixture-workspaces
#[test]
fn fixture_workspaces_list_async_runtimes() {
    assert_eq!(
        Vec::<AsyncDependency>::new(),
        workspace_async_runtimes(&fixture("clean")).expect("the clean fixture scans")
    );
    assert_eq!(
        vec![dependency("osq-kernel-loop", &["osq-kernel-loop", "tokio"])],
        workspace_async_runtimes(&fixture("direct")).expect("the direct fixture scans")
    );
    assert_eq!(
        vec![dependency(
            "osq-feature-run",
            &["osq-feature-run", "helper", "smol"]
        )],
        workspace_async_runtimes(&fixture("transitive")).expect("the transitive fixture scans")
    );
    assert_eq!(
        Vec::<AsyncDependency>::new(),
        workspace_async_runtimes(&fixture("app")).expect("the app fixture scans")
    );
    let error = workspace_async_runtimes(&fixture("no-lock")).expect_err("the fixture has no lock");
    assert_names(&error, &fixture("no-lock").join("Cargo.lock"));
}

/// Covers: rust-linter/async-runtimes-in-fixture-workspaces
#[test]
fn every_runtime_package_is_gated_and_members_are_sorted() {
    let root = scratch("async-runtime-runtimes");
    write_file(
        &root,
        "Cargo.toml",
        concat!(
            "[workspace]\n",
            "members = [\"crates/core/zeta\", \"crates/core/alpha\", \"crates/core/middle\"]\n",
        ),
    );
    for (member, name, runtime) in [
        ("zeta", "zeta", "smol"),
        ("alpha", "alpha", "tokio"),
        ("middle", "middle", "async-std"),
    ] {
        write_file(
            &root,
            &format!("crates/core/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\n"),
        );
        write_file(
            &root,
            "Cargo.lock",
            &format!(
                "{}\n[[package]]\nname = \"{name}\"\nversion = \"0.0.0\"\ndependencies = [\"{runtime}\"]\n",
                fs::read_to_string(root.join("Cargo.lock")).unwrap_or_default()
            ),
        );
    }
    let expected = vec![
        dependency("alpha", &["alpha", "tokio"]),
        dependency("middle", &["middle", "async-std"]),
        dependency("zeta", &["zeta", "smol"]),
    ];
    assert_eq!(
        expected,
        workspace_async_runtimes(&root).expect("the scratch workspace scans")
    );
}

/// Covers: rust-linter/async-runtimes-in-fixture-workspaces
#[test]
fn member_manifest_errors_name_the_file() {
    let root = scratch("async-runtime-member");
    write_file(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/core\"]\n",
    );
    write_file(&root, "Cargo.lock", "version = 4\n");
    let manifest = root.join("crates/core/Cargo.toml");

    let missing = workspace_async_runtimes(&root).expect_err("the member manifest is missing");
    assert_names(&missing, &manifest);

    write_file(
        &root,
        "crates/core/Cargo.toml",
        "[package]\nversion = \"0.0.0\"\n",
    );
    let unnamed = workspace_async_runtimes(&root).expect_err("the manifest has no name");
    assert_names(&unnamed, &manifest);
}
