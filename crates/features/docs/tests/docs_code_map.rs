//! Proves a capability page's code map comes from the link graph's tags.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Call, Feature};
use osq_feature_docs::DocsFeature;
use serde_json::{Value, json};

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Writes the scenario's small workspace and living specs under the temp
/// folder, and returns its root.
fn workspace(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    write(&root.join("Cargo.toml"), "[workspace]\nmembers = [\"a\"]\n");
    write(&root.join("a/Cargo.toml"), "[package]\nname = \"a\"\n");
    write(
        &root.join("a/src/lib.rs"),
        "//! A small tax crate.\n//!\n/// Implements: tax/round-once\n#[derive(Debug)]\npub struct Tax;\n\n/// Implements: tax/round-once\n#[must_use]\npub fn round() -> i32 {\n    1\n}\n\nmod inner {\n    //! Implements: tax/round-once\n}\n",
    );
    write(
        &root.join("a/src/first.rs"),
        "/// Implements: tax/round-once\npub fn half() -> i32 { 1 }\n",
    );
    write(
        &root.join("a/src/zone.rs"),
        "/// Implements: zone/border\npub fn border() {}\n",
    );
    write(
        &root.join("a/tests/tax.rs"),
        "/// Covers: tax/half-up\n#[test]\nfn rounds() {}\n\n/// Covers: tax/half-up\n#[test]\nfn rounds_again() {}\n",
    );
    write(
        &root.join("a/tests/vat.rs"),
        "/// Covers: vat/zero-rate\n#[test]\nfn zero_rate() {}\n",
    );
    write(
        &root.join("openspec/specs/tax/spec.md"),
        "# tax Specification\n\n## Purpose\nTaxes.\n\n## Requirements\n\n### Requirement: Round once\nThe system SHALL round once.\n\n#### Scenario: Half up\n- **WHEN** a number rounds\n- **THEN** it rounds half up\n\n#### Scenario: No test\n- **WHEN** no test covers it\n- **THEN** nothing happens\n\n### Requirement: Loose\nThe system SHALL be loose.\n\n#### Scenario: No code\n- **WHEN** no code implements it\n- **THEN** nothing happens\n",
    );
    write(
        &root.join("openspec/specs/untagged/spec.md"),
        "# untagged Specification\n\n## Purpose\nHas no tags.\n\n## Requirements\n\n### Requirement: Round once\nThe system SHALL round once.\n\n#### Scenario: Half up\n- **WHEN** a number rounds\n- **THEN** it rounds half up\n",
    );
    write(
        &root.join("openspec/specs/vat/spec.md"),
        "# vat Specification\n\n## Purpose\nValue added tax.\n\n## Requirements\n\n### Requirement: Rate\nThe system SHALL tax a rate.\n\n#### Scenario: Zero rate\n- **WHEN** the rate is zero\n- **THEN** nothing is added\n",
    );
    write(
        &root.join("openspec/specs/zone/spec.md"),
        "# zone Specification\n\n## Purpose\nZones.\n\n## Requirements\n\n### Requirement: Border\nThe system SHALL draw a border.\n\n#### Scenario: Edge\n- **WHEN** a border is drawn\n- **THEN** an edge is drawn\n",
    );
    root
}

/// Calls the docs operation on `root` and returns its document.
fn docs(root: &Path) -> Value {
    DocsFeature
        .call(&Call::new(root, "docs", json!({})))
        .map(|reply| reply.document)
        .expect("the docs operation answers")
}

/// The capability page of `name` in `document`.
fn page<'a>(document: &'a Value, name: &str) -> &'a Value {
    document["capabilities"]
        .as_array()
        .expect("capabilities is a list")
        .iter()
        .find(|page| page["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("{name} has a page"))
}

/// Proves the code map entries, functions, tests and null cases.
///
/// Covers: rust-docs/code-behind-each-scenario
#[test]
fn code_behind_each_scenario() {
    let root = workspace("docs_code_map");
    let document = docs(&root);

    let tax_functions = json!([
        {"file": "a/src/first.rs", "line": 2, "name": "half"},
        {"file": "a/src/lib.rs", "line": 5, "name": "Tax"},
        {"file": "a/src/lib.rs", "line": 9, "name": "round"},
    ]);
    assert_eq!(
        page(&document, "tax")["codeMap"],
        json!([
            {
                "requirement": "Round once",
                "scenario": "Half up",
                "functions": tax_functions,
                "tests": ["a/tests/tax.rs"],
            },
            {
                "requirement": "Round once",
                "scenario": "No test",
                "functions": tax_functions,
                "tests": [],
            },
            {
                "requirement": "Loose",
                "scenario": "No code",
                "functions": [],
                "tests": [],
            },
        ])
    );

    assert_eq!(page(&document, "untagged")["codeMap"], Value::Null);
    assert_eq!(
        page(&document, "vat")["codeMap"],
        json!([
            {
                "requirement": "Rate",
                "scenario": "Zero rate",
                "functions": [],
                "tests": ["a/tests/vat.rs"],
            },
        ])
    );
    assert_eq!(
        page(&document, "zone")["codeMap"],
        json!([
            {
                "requirement": "Border",
                "scenario": "Edge",
                "functions": [
                    {"file": "a/src/zone.rs", "line": 2, "name": "border"},
                ],
                "tests": [],
            },
        ])
    );
}
