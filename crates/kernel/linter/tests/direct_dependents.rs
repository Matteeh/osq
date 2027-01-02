//! Direct dependent workspace scan tests.

use osq_kernel_linter::{ScanError, part_uses, workspace_direct_dependents, workspace_member_uses};
use std::fs;
use std::path::{Path, PathBuf};

/// The fixture workspaces for the direct dependents scan.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/async-runtime")
        .join(name)
}

/// Returns the direct dependents of `package` in a fixture workspace.
fn dependents(root: &Path, package: &str) -> Vec<String> {
    workspace_direct_dependents(root, package).expect("the fixture workspace scans")
}

/// Turns string literals into owned strings for comparison.
fn names(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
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

/// Covers: rust-linter/direct-dependents-in-fixture-workspaces
#[test]
fn fixture_workspaces_list_direct_dependents() {
    assert_eq!(
        names(&["osq-kernel-vcs"]),
        dependents(&fixture("clean"), "serde_json")
    );
    assert_eq!(Vec::<String>::new(), dependents(&fixture("clean"), "tokio"));
    assert_eq!(
        names(&["osq-kernel-loop"]),
        dependents(&fixture("direct"), "tokio")
    );
    assert_eq!(
        names(&["osq-feature-run"]),
        dependents(&fixture("transitive"), "helper")
    );
    assert_eq!(
        Vec::<String>::new(),
        dependents(&fixture("transitive"), "smol")
    );
    assert_eq!(names(&["osq-server"]), dependents(&fixture("app"), "tokio"));
    let error = workspace_direct_dependents(&fixture("no-lock"), "tokio")
        .expect_err("the fixture has no lock");
    assert_names(&error, &fixture("no-lock").join("Cargo.lock"));
}

/// Covers: rust-linter/direct-dependents-in-fixture-workspaces
#[test]
fn direct_dependents_are_sorted_and_exclude_indirect_reaches() {
    let root = scratch("direct-dependents-sorted");
    write_file(
        &root,
        "Cargo.toml",
        concat!(
            "[workspace]\n",
            "members = [\"crates/apps/server\", \"crates/kernel/loop\", ",
            "\"crates/features/run\", \"crates/core\"]\n",
        ),
    );
    for (member, name) in [
        ("crates/apps/server", "osq-server"),
        ("crates/kernel/loop", "osq-kernel-loop"),
        ("crates/features/run", "osq-feature-run"),
        ("crates/core", "osq-core"),
    ] {
        write_file(
            &root,
            &format!("{member}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\n"),
        );
    }
    write_file(
        &root,
        "Cargo.lock",
        concat!(
            "version = 4\n",
            "[[package]]\nname = \"osq-server\"\ndependencies = [\"notify\"]\n",
            "[[package]]\nname = \"osq-kernel-loop\"\ndependencies = [\"notify\"]\n",
            "[[package]]\nname = \"osq-feature-run\"\ndependencies = [\"helper 0.1.0\"]\n",
            "[[package]]\nname = \"helper\"\ndependencies = [\"notify\"]\n",
            "[[package]]\nname = \"osq-core\"\n",
        ),
    );
    assert_eq!(
        names(&["osq-kernel-loop", "osq-server"]),
        dependents(&root, "notify")
    );
}

/// Covers: rust-linter/members-and-what-they-use
#[test]
fn members_and_what_they_use() {
    let root = scratch("member-uses");
    write_file(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"z\", \"a\", \"deep/b\"]\n",
    );
    for (member, name) in [("z", "top"), ("a", "middle"), ("deep/b", "low")] {
        write_file(
            &root,
            &format!("{member}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\n"),
        );
    }
    let missing = workspace_member_uses(&root).expect_err("there is no lock yet");
    assert_names(&missing, &root.join("Cargo.lock"));
    write_file(
        &root,
        "Cargo.lock",
        concat!(
            "version = 4\n",
            "[[package]]\nname = \"low\"\ndependencies = [\"serde\"]\n",
            "[[package]]\nname = \"middle\"\ndependencies = [\"low\"]\n",
            "[[package]]\nname = \"serde\"\n",
            "[[package]]\nname = \"top\"\ndependencies = [\"low\", \"middle\", \"serde\"]\n",
        ),
    );
    let uses: Vec<(String, Vec<String>)> = workspace_member_uses(&root)
        .expect("the workspace scans")
        .into_iter()
        .map(|entry| (entry.member, entry.uses))
        .collect();
    assert_eq!(
        uses,
        [
            ("z".to_owned(), names(&["a", "deep/b"])),
            ("a".to_owned(), names(&["deep/b"])),
            ("deep/b".to_owned(), Vec::new()),
        ]
    );
}

/// Covers: rust-linter/parts-and-what-they-use
#[test]
fn parts_and_what_they_use() {
    let root = scratch("part-uses");
    assert!(part_uses(&root).expect("no manifest, no parts").is_empty());
    write_file(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"shop\", \"price/a\", \"price/b\", \"lost\"]\n",
    );
    for member in ["shop", "price/a", "price/b", "lost"] {
        let name = member.replace('/', "-");
        write_file(
            &root,
            &format!("{member}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\n"),
        );
    }
    for (part, globs) in [
        ("selling", "shop/**"),
        ("pricing", "price/**"),
        ("web", "web/**"),
    ] {
        write_file(
            &root,
            &format!("openspec/specs/{part}/spec.md"),
            &format!(
                "# {part}\n\n## Requirements\n\n### Requirement: Code ownership\n<!-- source: {globs} -->\nIt SHALL own them.\n"
            ),
        );
    }
    let missing = part_uses(&root).expect_err("there is no lock yet");
    assert_names(&missing, &root.join("Cargo.lock"));
    write_file(
        &root,
        "Cargo.lock",
        concat!(
            "version = 4\n",
            "[[package]]\nname = \"lost\"\ndependencies = [\"shop\"]\n",
            "[[package]]\nname = \"price-a\"\ndependencies = [\"price-b\"]\n",
            "[[package]]\nname = \"price-b\"\n",
            "[[package]]\nname = \"shop\"\ndependencies = [\"lost\", \"price-a\", \"price-b\"]\n",
        ),
    );
    let parts: Vec<(String, Vec<String>)> = part_uses(&root)
        .expect("the workspace scans")
        .into_iter()
        .map(|(part, uses)| (part, uses.into_iter().collect()))
        .collect();
    assert_eq!(
        parts,
        [
            ("pricing".to_owned(), Vec::new()),
            ("selling".to_owned(), names(&["pricing"])),
        ]
    );
}
