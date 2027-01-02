//! Proves the operation that starts a change from a title and a brief.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Access, Call, Feature, FeatureError, Invocation, Operation};
use osq_feature_plan::PlanFeature;
use serde_json::{Value, json};

/// The fixed clock: 2026-10-24.
const NOW: i64 = 1_792_843_200_000;

/// Creates a canonical scratch root for one test, removing any left-over folder.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("start_change")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    fs::canonicalize(&root).expect("the scratch root resolves")
}

/// Calls `start_change` on a root.
fn start(root: &Path, input: Value) -> Result<Value, FeatureError> {
    PlanFeature::at(NOW)
        .call(&Call::new(root, "start_change", input))
        .map(|reply| reply.document)
}

/// The names of the change folders of a root, sorted.
fn folders(root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join("openspec/changes")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .map(|entry| {
            entry
                .expect("the entry reads")
                .file_name()
                .into_string()
                .expect("the name is UTF-8")
        })
        .collect();
    names.sort();
    names
}

/// Proves the operation's data.
///
/// Covers: rust-plan/start-change-data
#[test]
fn start_change_data() {
    let operations = PlanFeature::new().operations();
    let found = operations
        .iter()
        .find(|operation| operation.name == "start_change");
    let expected = Operation::new(
        "start_change",
        "Start a new change from a title and a brief",
    )
    .with_access(Access::Plan)
    .at_path("new-change")
    .with_input("title", "a few words that name the change")
    .with_input("brief", "what should be different afterwards, and why")
    .as_tool();
    assert_eq!(found, Some(&expected));
}

/// Proves that the operation writes what the command writes.
///
/// Covers: rust-plan/a-change-from-the-browser
#[test]
fn a_change_from_the_browser() {
    let by_tap = scratch("tap");
    let by_command = scratch("command");
    fs::write(by_command.join("b.md"), "Do it.\n").expect("the brief is written");
    let answer = start(
        &by_tap,
        json!({ "title": "  Gateway:\n first  route ", "brief": "Do it.\n" }),
    )
    .expect("the change starts");
    assert_eq!(answer, json!({ "folder": "001-gateway-first-route" }));
    PlanFeature::at(NOW)
        .run(&Invocation::new(
            by_command.clone(),
            "plan",
            vec![
                "Gateway: first route".to_owned(),
                "--brief".to_owned(),
                "b.md".to_owned(),
            ],
        ))
        .expect("the command plans");
    for file in ["proposal.md", "tasks.md", "tasks/1.md", "brief.md"] {
        let path = Path::new("openspec/changes/001-gateway-first-route").join(file);
        let tapped = fs::read_to_string(by_tap.join(&path)).expect("the file reads");
        let commanded = fs::read_to_string(by_command.join(&path)).expect("the file reads");
        assert_eq!(tapped, commanded, "{file}");
    }
    let prompt = |root: &Path| {
        fs::read_to_string(root.join("openspec/changes/001-gateway-first-route/plan-prompt.md"))
            .expect("the prompt reads")
            .replace(&root.display().to_string(), "<root>")
    };
    assert_eq!(prompt(&by_tap), prompt(&by_command));
    assert!(prompt(&by_tap).contains("# Change: 001 - Gateway: first route"));

    let second = start(&by_tap, json!({ "title": "Second", "brief": "More." }));
    assert_eq!(
        second.expect("the second starts"),
        json!({ "folder": "002-second" })
    );
}

/// Proves every row of "Changes that do not start".
///
/// Covers: rust-plan/changes-that-do-not-start
#[test]
fn changes_that_do_not_start() {
    let root = scratch("refusals");
    for folder in ["003-dark-mode", "archive/002-old-look"] {
        let path = root.join("openspec/changes").join(folder);
        fs::create_dir_all(&path).expect("the folder is created");
        fs::write(path.join("proposal.md"), "---\ntitle: T\n---\n").expect("the file is written");
    }
    let before = folders(&root);
    let rows = [
        (json!({ "brief": "b" }), "title must be a string"),
        (json!({ "title": "a" }), "brief must be a string"),
        (
            json!({ "title": " 42 ", "brief": "b" }),
            "title needs a letter from a to z",
        ),
        (
            json!({ "title": "!!", "brief": "b" }),
            "title needs a letter from a to z",
        ),
        (json!({ "title": "a", "brief": " \n" }), "brief is empty"),
    ];
    for (input, message) in rows {
        match start(&root, input.clone()) {
            Err(FeatureError::Usage { message: given, .. }) => assert_eq!(given, message),
            other => panic!("{input}: expected a usage error, got {other:?}"),
        }
    }
    match start(&root, json!({ "title": "Dark mode!", "brief": "b" })) {
        Err(error @ FeatureError::Conflict { .. }) => assert_eq!(
            error.to_string(),
            "change 003-dark-mode has this title already"
        ),
        other => panic!("expected a conflict, got {other:?}"),
    }
    assert_eq!(folders(&root), before, "nothing was written");
    let again = start(&root, json!({ "title": "Old look", "brief": "b" }));
    assert_eq!(
        again.expect("a finished change's title is free"),
        json!({ "folder": "004-old-look" })
    );
}
