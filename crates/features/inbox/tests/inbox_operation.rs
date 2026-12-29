//! Proves the inbox feature's operation against the command and its goldens.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Access, Call, Feature, FeatureError, Invocation};
use osq_feature_inbox::InboxFeature;
use osq_kernel_storage::watch_state_dir;
use serde_json::{Value, json};

/// The fixed time every golden was printed at.
const NOW_MS: i64 = 1_792_843_200_000;

/// The cursor the operation finds and must leave untouched.
const CURSOR: &str = "{\"lastLook\":\"2026-10-01T10:00:00.000Z\"}\n";

/// A fresh scratch base folder named after one test.
fn scratch(name: &str) -> PathBuf {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("inbox_operation")
        .join(name);
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("the scratch base is created");
    base
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file's parent exists"))
        .expect("the file's parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Copies `from` into `to`, including every file and folder.
fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the copy target folder is created");
    for entry in fs::read_dir(from)
        .expect("the copy source is readable")
        .flatten()
    {
        let path = entry.path();
        let target = to.join(entry.file_name());
        if entry
            .file_type()
            .expect("the copied entry has a file type")
            .is_dir()
        {
            copy_dir(&path, &target);
        } else {
            fs::copy(&path, &target).expect("the copy source is copied");
        }
    }
}

/// The cursor file path under `home` for `root`.
fn cursor_path(root: &Path, home: &Path) -> PathBuf {
    let state = watch_state_dir(root, home);
    let name = state
        .file_name()
        .expect("the watch state has a file name")
        .to_string_lossy();
    home.join(".osq")
        .join("last-look")
        .join(format!("{name}.json"))
}

/// The committed golden the operation must match.
fn golden() -> Value {
    serde_json::from_str(include_str!("fixtures/json-golden/repo-cursor.json"))
        .expect("the golden is JSON")
}

/// Proves the feature lists the single inbox operation.
///
/// Covers: rust-inbox/inbox-operation-data
#[test]
fn inbox_operation_data() {
    let operations = InboxFeature::new().operations();
    assert_eq!(operations.len(), 1);
    let operation = &operations[0];
    assert_eq!(operation.name, "inbox");
    assert_eq!(
        operation.summary,
        "What needs you, what runs, and what landed"
    );
    assert_eq!(operation.access, Access::Read);
    assert_eq!(operation.path.as_deref(), Some("inbox"));
    assert_eq!(operation.inputs, []);
}

/// Proves the operation matches the golden twice without moving the cursor.
///
/// Covers: rust-inbox/inbox-operation-leaves-the-cursor
#[test]
fn inbox_operation_leaves_the_cursor() {
    let base = scratch("inbox_operation_leaves_the_cursor");
    let root = base.join("checkout");
    let home = base.join("home");
    fs::create_dir_all(&home).expect("the scratch home is created");
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/repo"),
        &root,
    );
    let cursor = cursor_path(&root, &home);
    write(&cursor, CURSOR);
    let expected = golden();

    let feature = InboxFeature::at(NOW_MS).with_home(&home);
    let call = Call::new(&root, "inbox", json!({}));
    for _ in 0..2 {
        let reply = feature.call(&call).expect("the inbox operation answers");
        assert_eq!(reply.document, expected);
        assert_eq!(
            fs::read_to_string(&cursor).expect("the cursor file is read"),
            CURSOR
        );
    }

    let output = InboxFeature::at(NOW_MS)
        .with_home(&home)
        .run(&Invocation::new(
            &root,
            "inbox",
            vec![String::from("--json")],
        ))
        .expect("inbox --json succeeds")
        .text;
    let document: Value = serde_json::from_str(&output).expect("the command prints JSON");
    assert_eq!(document, expected);
}

/// Proves the operation answers unknown operations and failures like the command.
///
/// Covers: rust-inbox/inbox-operation-errors
#[test]
fn inbox_operation_errors() {
    let base = scratch("inbox_operation_errors");
    let empty = base.join("empty");
    fs::create_dir_all(&empty).expect("the empty project is created");
    let error = InboxFeature::new()
        .call(&Call::new(&empty, "graph", json!({})))
        .expect_err("an unknown operation is refused");
    assert_eq!(error, FeatureError::unknown_operation("graph"));

    let project = base.join("nope");
    let home = base.join("home");
    fs::create_dir_all(&project).expect("the scratch project is created");
    fs::create_dir_all(&home).expect("the scratch home is created");
    write(&project.join("osq.toml"), "nope = 1\n");
    let error = InboxFeature::at(NOW_MS)
        .with_home(&home)
        .call(&Call::new(&project, "inbox", json!({})))
        .expect_err("the broken config fails the operation");
    assert!(
        matches!(&error, FeatureError::Failed { command, .. } if command == "inbox"),
        "{error}"
    );
    assert!(error.to_string().starts_with("inbox failed: "), "{error}");
}
