//! Proves the executor prompt says what a retry restored and left out.

use std::fs;
use std::path::{Path, PathBuf};

use osq_feature_run::{PriorAttempt, RestoredWork, executor_prompt, executor_prompt_restored};

/// The restored-work note line the prompt carries.
const NOTE: &str = "- The working tree already holds the patch's changes to every path it does not leave out. Keep what serves the task, finish it within Scope, and change no left-out path.";

/// The run crate's test fixtures folder.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

/// Creates a fresh copy of the prompt fixture under `CARGO_TARGET_TMPDIR`.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    copy_tree(&fixtures().join("prompt-project"), &root);
    root
}

/// Copies a folder tree, dot folders and files included.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the target folder is created");
    for entry in fs::read_dir(from).expect("the source folder is read") {
        let entry = entry.expect("the folder entry is read");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry type is read").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("the file is copied");
        }
    }
}

/// Writes one file under a base folder, creating its parent folders.
fn write_file(base: &Path, relative: &str, text: &str) {
    let path = base.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the file's parent is created");
    }
    fs::write(path, text).expect("the file is written");
}

/// Proves the restored-work section sits between prior context and delta specs.
///
/// Covers: rust-run/restored-work-in-the-prompt
#[test]
fn restored_work_in_the_prompt() {
    let root = scratch("prompt_restored/restored_work_in_the_prompt");
    let change = root.join("openspec").join("changes").join("002-bare");
    write_file(
        &change,
        "specs/alpha/spec.md",
        "## ADDED Requirements\n\n### Requirement: Alpha rule\nThe alpha capability SHALL work.\n",
    );
    let prior = PriorAttempt {
        attempt: 2,
        reason: Some("scope_violation".to_owned()),
        output: Some("other.txt".to_owned()),
    };
    let restored = RestoredWork {
        patch: "openspec/changes/002-bare/.run/dead/1.patch".to_owned(),
        left_out: vec!["other.txt".to_owned(), "z.txt".to_owned()],
    };
    let plain = executor_prompt(&root, &change, "1", &prior).expect("the plain prompt builds");
    let restored_prompt = executor_prompt_restored(&root, &change, "1", &prior, &restored)
        .expect("the restored prompt builds");

    let section = [
        "Restored Work:",
        "- Patch: openspec/changes/002-bare/.run/dead/1.patch",
        "- Left Out: other.txt",
        "- Left Out: z.txt",
        NOTE,
    ];
    let lines: Vec<&str> = restored_prompt.lines().collect();
    let start = lines
        .iter()
        .position(|line| *line == "Restored Work:")
        .expect("the restored section is present");
    assert_eq!(lines[start - 1], "", "a blank line precedes the section");
    assert_eq!(
        &lines[start..start + section.len()],
        &section,
        "the section lines"
    );
    assert_eq!(
        lines[start + section.len()],
        "",
        "a blank line follows the section"
    );
    assert_eq!(
        lines[start + section.len() + 1],
        "Delta Specs:",
        "the delta section follows"
    );

    let mut removed = restored_prompt
        .lines()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    removed.drain(start - 1..start + section.len());
    assert_eq!(
        removed.join("\n"),
        plain,
        "removing the section gives executor_prompt's text"
    );
}
