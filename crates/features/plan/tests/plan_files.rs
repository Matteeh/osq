//! Proves the five plan file operations on a change that waits for approval.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Access, Call, Feature, FeatureError, Operation};
use osq_feature_plan::PlanFeature;
use serde_json::{Value, json};

/// Creates a canonical scratch root for one test, removing any left-over folder.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_files")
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

/// Reads every file under `base` into its relative path and bytes.
fn snapshot(base: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    collect(base, base, &mut files);
    files
}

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

/// Calls one plan operation on `root`, giving its JSON reply.
fn call(root: &Path, operation: &str, input: Value) -> Result<Value, FeatureError> {
    PlanFeature::new()
        .call(&Call::new(root, operation, input))
        .map(|reply| reply.document)
}

/// Calls one plan operation and gives the text it answers with.
fn answered(root: &Path, operation: &str, input: Value) -> String {
    let value = call(root, operation, input).unwrap_or_else(|error| panic!("{operation}: {error}"));
    value.as_str().expect("the reply is a text").to_owned()
}

/// Expects a `Conflict` error whose message is `expected`.
fn expect_conflict(result: Result<Value, FeatureError>, expected: &str) {
    match result {
        Err(error) => {
            assert!(
                matches!(&error, FeatureError::Conflict { .. }),
                "expected a conflict, got {error:?}"
            );
            assert_eq!(error.to_string(), expected, "the conflict message");
        }
        Ok(value) => panic!("expected a conflict, got {value:?}"),
    }
}

/// Expects a `NotFound` error whose message is `expected`.
fn expect_not_found(result: Result<Value, FeatureError>, expected: &str) {
    match result {
        Err(error) => {
            assert!(
                matches!(&error, FeatureError::NotFound { .. }),
                "expected not found, got {error:?}"
            );
            assert_eq!(error.to_string(), expected, "the not-found text");
        }
        Ok(value) => panic!("expected not found, got {value:?}"),
    }
}

/// Expects a `Usage` error whose message is `expected`.
fn expect_usage(result: Result<Value, FeatureError>, expected: &str) {
    match result {
        Err(FeatureError::Usage { message, .. }) => {
            assert_eq!(message, expected, "the usage message");
        }
        Err(error) => panic!("expected a usage error, got {error:?}"),
        Ok(value) => panic!("expected a usage error, got {value:?}"),
    }
}

/// Proves the five operations and their metadata.
///
/// Covers: rust-plan/plan-file-operation-data
#[test]
fn plan_file_operation_data() {
    let operations = PlanFeature::new().operations();
    let expected = vec![
        Operation::new("list_files", "List every file in a change folder")
            .with_access(Access::Read)
            .with_input("change", "the change's id or full folder name")
            .as_tool(),
        Operation::new("read_file", "Read one file in a change folder")
            .with_access(Access::Read)
            .with_input("change", "the change's id or full folder name")
            .with_input("path", "the file's path inside the change folder")
            .as_tool(),
        Operation::new("write_file", "Write one file in a change folder")
            .with_access(Access::Plan)
            .with_input("change", "the change's id or full folder name")
            .with_input("path", "the file's path inside the change folder")
            .with_input("text", "the text to write")
            .as_tool(),
        Operation::new(
            "edit_file",
            "Replace one exact occurrence in a change folder file",
        )
        .with_access(Access::Plan)
        .with_input("change", "the change's id or full folder name")
        .with_input("path", "the file's path inside the change folder")
        .with_input("old_text", "the text to replace")
        .with_input("new_text", "the replacement text")
        .as_tool(),
        Operation::new("delete_file", "Delete one file from a change folder")
            .with_access(Access::Plan)
            .with_input("change", "the change's id or full folder name")
            .with_input("path", "the file's path inside the change folder")
            .as_tool(),
    ];
    let first_five = &operations[..5];
    assert_eq!(first_five, expected, "the five plan file operations");
    for operation in first_five {
        assert!(operation.tool, "{} is a tool", operation.name);
        assert!(operation.path.is_none(), "{} has no path", operation.name);
    }
}

/// Proves writing, listing, reading and deleting files by number or folder.
///
/// Covers: rust-plan/plan-files-of-a-change-that-waits
#[test]
fn plan_files_of_a_change_that_waits() {
    let root = scratch("waiting");
    write(
        &root,
        "openspec/changes/001-demo/proposal.md",
        "Proposal.\n",
    );
    let answered_text = answered(
        &root,
        "write_file",
        json!({"change": "001", "path": "tasks/1.md", "text": "hå"}),
    );
    assert_eq!(answered_text, "wrote tasks/1.md (3 bytes)");
    assert_eq!(
        fs::read_to_string(root.join("openspec/changes/001-demo/tasks/1.md"))
            .expect("the written file reads"),
        "hå",
        "the written text"
    );
    assert_eq!(
        answered(&root, "list_files", json!({"change": "1"})),
        "proposal.md\ntasks/1.md",
        "the sorted file list"
    );
    assert_eq!(
        answered(
            &root,
            "read_file",
            json!({"change": "001", "path": "tasks/1.md"})
        ),
        "hå",
        "the file text"
    );
    assert_eq!(
        answered(
            &root,
            "delete_file",
            json!({"change": "1", "path": "tasks/1.md"})
        ),
        "deleted tasks/1.md",
        "the delete answer"
    );
    expect_not_found(
        call(
            &root,
            "read_file",
            json!({"change": "001", "path": "tasks/1.md"}),
        ),
        "file not found: tasks/1.md",
    );
}

/// Proves every row of the edit table.
///
/// Covers: rust-plan/plan-file-edits
#[test]
fn plan_file_edits() {
    let root = scratch("edits");
    write(&root, "openspec/changes/001-demo/proposal.md", "a b b");
    let rows: [(&str, &str, &str, &str); 4] = [
        ("a", "ok", "edited proposal.md", "c b b"),
        (
            "z",
            "conflict",
            "old_text not found in proposal.md",
            "a b b",
        ),
        (
            "b",
            "conflict",
            "old_text occurs 2 times in proposal.md",
            "a b b",
        ),
        ("", "usage", "old_text is empty", "a b b"),
    ];
    for (old_text, kind, expected, after) in rows {
        let proposal = root.join("openspec/changes/001-demo/proposal.md");
        fs::write(&proposal, "a b b").expect("the proposal is reset");
        let result = call(
            &root,
            "edit_file",
            json!({
                "change": "001-demo",
                "path": "proposal.md",
                "old_text": old_text,
                "new_text": "c",
            }),
        );
        match kind {
            "ok" => {
                let value = result.unwrap_or_else(|error| panic!("{old_text:?}: {error}"));
                assert_eq!(value, json!(expected), "the edit answer");
            }
            "conflict" => expect_conflict(result, expected),
            _ => expect_usage(result, expected),
        }
        assert_eq!(
            fs::read_to_string(&proposal).expect("the proposal reads"),
            after,
            "the proposal after old_text {old_text:?}"
        );
    }
}

/// Proves every row of the refusal table changes no file.
///
/// Covers: rust-plan/plan-file-refusals
#[test]
fn plan_file_refusals() {
    let root = scratch("refusals");
    write(
        &root,
        "openspec/changes/001-demo/proposal.md",
        "Proposal.\n",
    );
    write(
        &root,
        "openspec/changes/002-sealed/proposal.md",
        "Sealed.\n",
    );
    write(
        &root,
        "openspec/changes/002-sealed/.run/approved",
        "sha256:a\n",
    );
    write(
        &root,
        "openspec/changes/archive/003-old/proposal.md",
        "Old.\n",
    );
    write(
        &root,
        "openspec/changes/rejected/004-no/proposal.md",
        "No.\n",
    );
    let before = snapshot(&root);
    refusal_changes(&root);
    let after_changes = snapshot(&root);
    assert_eq!(after_changes, before, "no file changes");
    refusal_inputs(&root);
    assert_eq!(snapshot(&root), before, "no file changes");
}

/// Proves the change, path and operation refusals of the refusal table.
fn refusal_changes(root: &Path) {
    expect_conflict(
        call(
            root,
            "write_file",
            json!({"change": "002-sealed", "path": "x.md", "text": "x"}),
        ),
        "change 002-sealed is approved; only an unapproved change's files move",
    );
    expect_conflict(
        call(
            root,
            "write_file",
            json!({"change": "003-old", "path": "x.md", "text": "x"}),
        ),
        "change 003-old is approved; only an unapproved change's files move",
    );
    expect_not_found(
        call(
            root,
            "write_file",
            json!({"change": "004-no", "path": "x.md", "text": "x"}),
        ),
        "no change matches \"004-no\"; give the change's number, such as 7 or 007, or its full folder name",
    );
    expect_not_found(
        call(
            root,
            "write_file",
            json!({"change": "x]", "path": "x.md", "text": "x"}),
        ),
        "\"x]\" is not a change id; give the change's number, such as 7 or 007, or its full folder name",
    );
    expect_conflict(
        call(
            root,
            "write_file",
            json!({"change": "001-demo", "path": "../x.md", "text": "x"}),
        ),
        "path outside the change folder: ../x.md",
    );
    expect_usage(
        call(
            root,
            "write_file",
            json!({"change": "001-demo", "path": 7, "text": "x"}),
        ),
        "path must be a string",
    );
    let error = call(root, "move_file", json!({})).expect_err("move_file is refused");
    assert!(
        matches!(&error, FeatureError::UnknownOperation { .. }),
        "move_file gives unknown_operation: {error}"
    );
    assert_eq!(error.to_string(), "unknown operation: move_file");
}

/// Proves the input refusals of each operation and a missing file.
fn refusal_inputs(root: &Path) {
    expect_usage(
        call(
            root,
            "write_file",
            json!({"change": "001-demo", "path": "x.md"}),
        ),
        "text must be a string",
    );
    expect_usage(
        call(root, "list_files", json!({"change": 7})),
        "change must be a string",
    );
    expect_usage(
        call(root, "read_file", json!({"change": "001-demo"})),
        "path must be a string",
    );
    expect_usage(
        call(
            root,
            "edit_file",
            json!({"change": "001-demo", "path": "proposal.md", "old_text": "a"}),
        ),
        "new_text must be a string",
    );
    expect_usage(
        call(root, "delete_file", json!({"change": "001-demo"})),
        "path must be a string",
    );
    expect_not_found(
        call(
            root,
            "delete_file",
            json!({"change": "001-demo", "path": "missing.md"}),
        ),
        "file not found: missing.md",
    );
}

/// Runs git in `repo` with an identity given through `-c`.
fn git(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=Osq Test",
            "-c",
            "user.email=osq@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(repo)
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {args:?}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Proves a change approved in a worktree only is refused as approved.
///
/// Covers: rust-plan/plan-files-of-a-change-in-a-worktree
#[test]
fn plan_files_of_a_change_in_a_worktree() {
    let scratch = scratch("worktree");
    let repo = scratch.join("repo");
    let trees = scratch.join("trees");
    fs::create_dir_all(&repo).expect("the repository folder is created");
    git(&repo, &["init", "-q", "-b", "trunk"]);
    let tree_root = trees.display().to_string();
    write(
        &repo,
        "osq.toml",
        &format!(
            "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\nworktreeRoot = \"{tree_root}\"\n"
        ),
    );
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    fs::create_dir_all(&trees).expect("the trees folder is created");
    let worktree = trees.join("005-away");
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "osq/005-away",
            worktree.to_str().expect("the worktree path is text"),
            "trunk",
        ],
    );
    write(
        &worktree,
        "openspec/changes/005-away/proposal.md",
        "Proposal.\n",
    );
    write(
        &worktree,
        "openspec/changes/005-away/.run/approved",
        "sha256:aaaa\n",
    );
    let result = call(
        &repo,
        "read_file",
        json!({"change": "005-away", "path": "proposal.md"}),
    );
    expect_conflict(
        result,
        "change 005-away is approved; only an unapproved change's files move",
    );
}
