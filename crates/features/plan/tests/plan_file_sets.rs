//! Proves the two plan file set operations on a change that waits for approval.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Access, Call, Feature, FeatureError, Operation};
use osq_feature_plan::PlanFeature;
use serde_json::{Value, json};

/// Creates a canonical scratch root for one test, removing any left-over folder.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_file_sets")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    fs::canonicalize(&root).expect("the scratch root resolves")
}

/// Writes one file under `root`, creating its parent folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Calls one plan operation on `root`, giving its JSON reply.
fn call(root: &Path, operation: &str, input: Value) -> Result<Value, FeatureError> {
    PlanFeature::new()
        .call(&Call::new(root, operation, input))
        .map(|reply| reply.document)
}

/// Calls one plan operation and gives the value it answers with.
fn answered(root: &Path, operation: &str, input: Value) -> Value {
    call(root, operation, input).unwrap_or_else(|error| panic!("{operation}: {error}"))
}

/// Reads every file under `base` into its relative path and bytes.
fn snapshot(base: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    /// Adds one folder's files to `files`, descending into its folders.
    fn collect(base: &Path, folder: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(folder).expect("the folder is read") {
            let entry = entry.expect("the folder entry is read");
            let path = entry.path();
            if entry.file_type().expect("the entry type is read").is_dir() {
                collect(base, &path, files);
                continue;
            }
            let relative = path
                .strip_prefix(base)
                .expect("the file sits under the base folder")
                .to_owned();
            files.insert(relative, fs::read(&path).expect("the file is read"));
        }
    }
    let mut files = BTreeMap::new();
    collect(base, base, &mut files);
    files
}

/// Expects a `Usage` error with this message.
fn expect_usage(result: Result<Value, FeatureError>, expected: &str) {
    match result {
        Err(FeatureError::Usage { message, .. }) => assert_eq!(message, expected),
        Err(error) => panic!("expected a usage error, got {error:?}"),
        Ok(value) => panic!("expected a usage error, got {value:?}"),
    }
}

/// Expects a `Conflict` error with this message.
fn expect_conflict(result: Result<Value, FeatureError>, expected: &str) {
    match result {
        Err(error) => {
            assert!(
                matches!(&error, FeatureError::Conflict { .. }),
                "expected a conflict, got {error:?}"
            );
            assert_eq!(error.to_string(), expected);
        }
        Ok(value) => panic!("expected a conflict, got {value:?}"),
    }
}

/// Proves both set operations exist after the five, with their metadata.
///
/// Covers: rust-plan/plan-file-set-data
#[test]
fn plan_file_set_data() {
    let operations = PlanFeature::new().operations();
    let names: Vec<&str> = operations
        .iter()
        .map(|operation| operation.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "list_files",
            "read_file",
            "write_file",
            "edit_file",
            "delete_file",
            "read_files",
            "replace_files",
            "start_change",
            "talk",
        ],
        "the five operations, the two sets, the start, then the talk"
    );
    assert_eq!(
        operations[5],
        Operation::new("read_files", "Read every file in a change folder")
            .with_access(Access::Read)
            .with_input("change", "the change's id or full folder name"),
        "the read_files operation"
    );
    assert_eq!(
        operations[6],
        Operation::new("replace_files", "Replace every file in a change folder")
            .with_access(Access::Plan)
            .with_input("change", "the change's id or full folder name")
            .with_input("files", "the files to keep, by path to text"),
        "the replace_files operation"
    );
    for operation in &operations[5..7] {
        assert!(operation.path.is_none(), "{} has no path", operation.name);
        assert!(!operation.tool, "{} is no tool", operation.name);
    }
}

/// Proves a plan is read by id and replaced by its folder name.
///
/// Covers: rust-plan/a-plan-read-and-replaced
#[test]
fn a_plan_read_and_replaced() {
    let root = scratch("read_replaced");
    write(&root, "openspec/changes/001-a/proposal.md", "Old.\n");
    write(&root, "openspec/changes/001-a/tasks/1.md", "Task.\n");
    write(
        &root,
        "openspec/changes/001-a/.run/manifest.json",
        "{\"sealed\":false}\n",
    );
    assert_eq!(
        answered(&root, "read_files", json!({"change": "1"})),
        json!({
            "folder": "001-a",
            "files": {
                "proposal.md": "Old.\n",
                "tasks/1.md": "Task.\n",
            },
        }),
        "the two plan files read by id"
    );
    assert_eq!(
        answered(
            &root,
            "replace_files",
            json!({"change": "001-a", "files": {"specs/a/spec.md": "New.\n"}}),
        ),
        json!({"folder": "001-a", "files": 1}),
        "the replace answer"
    );
    assert_eq!(
        answered(&root, "read_files", json!({"change": "001-a"})),
        json!({
            "folder": "001-a",
            "files": {"specs/a/spec.md": "New.\n"},
        }),
        "only the one replaced file remains"
    );
    assert_eq!(
        fs::read_to_string(root.join("openspec/changes/001-a/.run/manifest.json"))
            .expect("the manifest reads"),
        "{\"sealed\":false}\n",
        "the change's .run stays"
    );
}

/// Proves every row of the refused set operations changes no file.
///
/// Covers: rust-plan/refused-plan-file-sets
#[test]
fn refused_plan_file_sets() {
    let root = scratch("refused");
    write(&root, "openspec/changes/001-a/proposal.md", "Keep.\n");
    write(&root, "openspec/changes/002-b/proposal.md", "Sealed.\n");
    write(&root, "openspec/changes/002-b/.run/approved", "sha256:a\n");
    let before = snapshot(&root);
    expect_usage(
        call(&root, "read_files", json!({})),
        "change must be a string",
    );
    expect_conflict(
        call(&root, "read_files", json!({"change": "2"})),
        "change 002-b is approved; only an unapproved change's files move",
    );
    expect_conflict(
        call(
            &root,
            "replace_files",
            json!({"change": "2", "files": {"proposal.md": "x"}}),
        ),
        "change 002-b is approved; only an unapproved change's files move",
    );
    for input in [
        json!({"change": "1"}),
        json!({"change": "1", "files": []}),
        json!({"change": "1", "files": {"a.md": 7}}),
    ] {
        expect_usage(
            call(&root, "replace_files", input),
            "files must be an object of path to text",
        );
    }
    expect_conflict(
        call(
            &root,
            "replace_files",
            json!({"change": "1", "files": {"../x": "bad"}}),
        ),
        "path outside the change folder: ../x",
    );
    assert_eq!(snapshot(&root), before, "no file changes");
}
