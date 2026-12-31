//! Proves the links operation says which parts use which other parts.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Call, Feature};
use osq_feature_docs::DocsFeature;
use serde_json::{Value, json};

/// Writes a file under `root`, creating its folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// A fresh scratch project.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("links_operation")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Writes a living capability that owns `globs`.
fn capability(root: &Path, name: &str, globs: &str) {
    write(
        root,
        &format!("openspec/specs/{name}/spec.md"),
        &format!(
            "# {name}\n\n## Requirements\n\n### Requirement: Code ownership\n<!-- source: {globs} -->\nIt SHALL own them.\n"
        ),
    );
}

/// Asks the operation on `root`.
fn links(root: &Path) -> Value {
    DocsFeature
        .call(&Call::new(root, "links", json!({})))
        .expect("the links operation answers")
        .document
}

/// Proves the uses of each part, a part of two crates and a crate of no part.
///
/// Covers: rust-docs/parts-that-use-each-other
#[test]
fn parts_that_use_each_other() {
    let root = scratch("parts");
    write(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"shop\", \"mail\", \"price/a\", \"price/b\", \"lost\"]\n",
    );
    for member in ["shop", "mail", "price/a", "price/b", "lost"] {
        let name = member.replace('/', "-");
        write(
            &root,
            &format!("{member}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\n"),
        );
    }
    write(
        &root,
        "Cargo.lock",
        concat!(
            "version = 4\n",
            "[[package]]\nname = \"lost\"\ndependencies = [\"mail\"]\n",
            "[[package]]\nname = \"mail\"\n",
            "[[package]]\nname = \"price-a\"\ndependencies = [\"price-b\"]\n",
            "[[package]]\nname = \"price-b\"\ndependencies = [\"mail\"]\n",
            "[[package]]\nname = \"shop\"\ndependencies = [\"lost\", \"price-a\", \"price-b\", \"serde\"]\n",
        ),
    );
    capability(&root, "selling", "shop/**");
    capability(&root, "pricing", "price/**");
    capability(&root, "letters", "mail/**");
    capability(&root, "website", "web/**");
    assert_eq!(
        links(&root),
        json!({ "parts": [
            { "name": "letters", "uses": [] },
            { "name": "pricing", "uses": ["letters"] },
            { "name": "selling", "uses": ["pricing"] },
        ] })
    );
}

/// Proves a project without a workspace, and one that does not read.
///
/// Covers: rust-docs/links-of-other-projects
#[test]
fn links_of_other_projects() {
    let root = scratch("other");
    capability(&root, "website", "web/**");
    assert_eq!(links(&root), json!({ "parts": [] }));
    write(&root, "Cargo.toml", "[package]\nname = \"one\"\n");
    let error = DocsFeature
        .call(&Call::new(&root, "links", json!({})))
        .expect_err("a workspace that does not read fails");
    assert!(error.to_string().starts_with("links failed: "), "{error}");
}
