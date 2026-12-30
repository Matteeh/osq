//! Proves the notice lines and review notices of an open plan.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Call, Feature, Invocation};
use osq_feature_show::ShowFeature;
use serde_json::{Value, json};

/// The fixture project the test copies.
fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/show-project")
}

/// Creates a scratch copy of the fixture with the notice settings and assumption.
fn copy_fixture(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    copy_dir(&fixture(), &root);
    write(
        &root.join("osq.toml"),
        "[notices]\nmaxShown = 1\nmaxTasks = 1\nrulePaths = [\"src/beta.ts\"]\n",
    );
    let proposal = root.join("openspec/changes/007-unplanned/proposal.md");
    let mut text = fs::read_to_string(&proposal).expect("the proposal reads");
    text.push_str("\n## Assumptions\n\n- It is fast.\n");
    write(&proposal, &text);
    root
}

/// Copies a directory tree recursively.
fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the destination folder is created");
    for entry in fs::read_dir(from)
        .expect("the source folder reads")
        .flatten()
    {
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry type reads").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("the file is copied");
        }
    }
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Runs show with one literal argument on a root.
fn show(root: &Path, argument: &str) -> String {
    ShowFeature
        .run(&Invocation::new(root, "show", vec![argument.to_owned()]))
        .expect("the change is shown")
        .text
}

/// Calls the change operation for one selector.
fn document(root: &Path, selector: &str) -> Value {
    ShowFeature
        .call(&Call::new(root, "change", json!({ "change": selector })))
        .expect("the change document is built")
        .document
}

/// The lines directly before the digest's `Change:` line.
fn before_change(text: &str) -> Vec<&str> {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.starts_with("Change: "))
        .expect("the digest has a Change line");
    lines[..at].to_vec()
}

/// Proves the notice lines and document notices of an open plan.
///
/// Covers: rust-show/notices-of-an-open-plan
#[test]
fn notices_of_an_open_plan() {
    let root = copy_fixture("show-notices");
    let active_text = show(&root, "1");
    let active_lines = before_change(&active_text);
    assert!(active_lines.ends_with(&[
        "Notices:",
        "  RED scope reaches osq's rules \u{2014} task 3: src/beta.ts",
        "  6 more: removes requirements, departs from an ADR, 3 tasks, package.json in scope, \
         tests.modify, new capability",
    ]));
    let unplanned_text = show(&root, "007");
    let unplanned_lines = before_change(&unplanned_text);
    assert!(unplanned_lines.ends_with(&[
        "Notices: Nothing unusual",
        "  GREY 1 assumption \u{2014} It is fast.",
    ]));

    let active = document(&root, "1");
    assert_eq!(active["review"]["notices"]["unusual"], json!(true));
    assert_eq!(active["review"]["notices"]["maxShown"], json!(1));
    assert_eq!(
        active["review"]["notices"]["notices"][0]["id"],
        json!("rules_path")
    );
    let unplanned = document(&root, "007");
    assert_eq!(unplanned["review"]["notices"]["unusual"], json!(false));
    assert_eq!(unplanned["review"]["notices"]["maxShown"], json!(1));

    for selector in ["002-approved", "011-rejected"] {
        let text = show(&root, selector);
        assert!(!text.contains("Notices:"), "{selector} prints no notice");
        let doc = document(&root, selector);
        assert_eq!(doc["review"], Value::Null, "{selector} review is null");
    }
}
