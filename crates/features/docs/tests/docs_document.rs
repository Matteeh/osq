//! Proves the docs feature's operation and the pages of the docs document.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Access, Call, Feature, FeatureError, Invocation, Operation};
use osq_feature_docs::DocsFeature;
use serde_json::{Value, json};

/// A fixture folder under the crate's `tests/fixtures` folder.
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Calls the docs operation on `root` and returns its document.
fn docs(root: &Path) -> Value {
    DocsFeature
        .call(&Call::new(root, "docs", json!({})))
        .map(|reply| reply.document)
        .expect("the docs operation answers")
}

/// Reads the TypeScript golden document of the fixture project.
fn golden() -> Value {
    let text =
        fs::read_to_string(fixture("golden/docs-project.json")).expect("the golden document reads");
    serde_json::from_str(&text).expect("the golden document parses")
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

/// The decision page of `number` in `document`.
fn adr<'a>(document: &'a Value, number: &str) -> &'a Value {
    document["adrs"]
        .as_array()
        .expect("adrs is a list")
        .iter()
        .find(|page| page["number"].as_str() == Some(number))
        .unwrap_or_else(|| panic!("{number} has a page"))
}

/// Proves `DocsFeature`'s name, empty commands, single operation and errors.
///
/// Covers: rust-docs/docs-operation-offered
#[test]
fn docs_operation_offered() {
    let feature = DocsFeature;
    assert_eq!(feature.name(), "docs");
    assert!(feature.commands().is_empty(), "the feature has no commands");
    let operations = feature.operations();
    assert_eq!(
        operations,
        vec![
            Operation::new(
                "docs",
                "Every capability and decision: rules, code, tests and recent changes",
            )
            .with_access(Access::Read)
            .at_path("docs"),
            Operation::new("links", "Which parts of the software use which other parts")
                .with_access(Access::Read)
                .at_path("links"),
        ]
    );
    assert!(
        operations.iter().all(|each| each.inputs.is_empty()),
        "no input is declared"
    );

    let root = fixture("golden");
    let unknown = feature
        .call(&Call::new(&root, "system", json!({})))
        .expect_err("another operation is refused");
    assert_eq!(unknown, FeatureError::unknown_operation("system"));
    let error = feature
        .run(&Invocation::new(&root, "docs", Vec::new()))
        .expect_err("the feature runs no command");
    assert_eq!(error, FeatureError::unknown_command("docs"));
}

/// Proves the fixture project's document equals TypeScript's golden.
///
/// Covers: rust-docs/fixture-docs
#[test]
fn fixture_docs() {
    assert_eq!(docs(&fixture("docs-project")), golden());
}

/// Proves a folder without openspec or decisions gives an empty document.
///
/// Covers: rust-docs/an-empty-project-has-empty-docs
#[test]
fn empty_project_has_empty_docs() {
    let root = fixture("golden");
    assert!(!root.join("openspec").exists(), "no openspec folder");
    assert!(!root.join("decisions").exists(), "no decisions folder");
    assert_eq!(
        docs(&root),
        json!({
            "version": 1,
            "groups": [],
            "capabilities": [],
            "adrs": [],
        })
    );
}

/// Proves the refunds page's group, requirements and governing decisions.
///
/// Covers: rust-docs/a-capability-page
#[test]
fn capability_page() {
    let document = docs(&fixture("docs-project"));
    let refunds = page(&document, "refunds");
    assert_eq!(refunds["group"], json!("billing"));
    assert_eq!(
        refunds["requirements"],
        json!([
            {
                "name": "Refund time",
                "scenarios": ["On time"],
                "shall": "A refund SHALL arrive within 3.5 days.",
            },
            {
                "name": "Refund note",
                "scenarios": [],
                "shall": "Every refund has a note on two lines",
            },
        ])
    );
    assert_eq!(
        refunds["decisions"],
        json!([
            {
                "number": "002",
                "title": "Log Every Amount",
                "rule": "Every amount is logged.",
                "appliesToAll": true,
            },
            {
                "number": "005",
                "title": "Billing Rules",
                "rule": "",
                "appliesToAll": false,
            },
        ])
    );
}

/// Proves pricing's five latest changes and refunds' untimed change entries.
///
/// Covers: rust-docs/the-last-changes-of-a-capability
#[test]
fn last_changes_of_a_capability() {
    let document = docs(&fixture("docs-project"));
    let pricing = page(&document, "pricing");
    let ids: Vec<&str> = pricing["recentChanges"]
        .as_array()
        .expect("recentChanges is a list")
        .iter()
        .map(|change| change["id"].as_str().expect("a change id is text"))
        .collect();
    assert_eq!(ids, ["007", "006", "005", "004", "003"]);

    let refunds = page(&document, "refunds");
    assert_eq!(
        refunds["recentChanges"],
        json!([
            {
                "id": "0010",
                "folder": "0010-late",
                "archivedOn": null,
                "goal": "Wait for v1.5 of it?",
            },
            {
                "id": "009",
                "folder": "009-refunds",
                "archivedOn": null,
                "goal": "",
            },
        ])
    );
}

/// Proves decision pages' appliesTo, capabilities, date, body and supersession.
///
/// Covers: rust-docs/a-decision-page
#[test]
fn decision_page() {
    let document = docs(&fixture("docs-project"));
    let billing = adr(&document, "005");
    assert_eq!(billing["appliesTo"], json!(["group:billing"]));
    assert_eq!(billing["capabilities"], json!(["pricing", "refunds"]));
    assert_eq!(billing["date"], Value::Null);
    assert_eq!(
        billing["body"],
        json!("Text before the title.\n\n\n## Decision\n\n# Not the title\nBoth.")
    );

    let yearly = adr(&document, "003");
    assert_eq!(yearly["supersededBy"], json!("004"));
}
