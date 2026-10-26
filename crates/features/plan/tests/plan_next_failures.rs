//! Proves the red default branch check and the active failures prompt section.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Feature, FeatureError, Invocation};
use osq_feature_plan::PlanFeature;

/// The two-item queue every failure row uses.
const QUEUE: &str =
    "## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\n\nB.\n";

/// The fixed time whose UTC date the brief records.
const TIME: i64 = 1_792_584_000_000;

/// Creates a scratch root for one row, removing any left-over folder.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Writes one file under a base folder, creating its parent folders.
fn write(base: &Path, relative: &str, text: &str) {
    let path = base.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the file's parent is created");
    }
    fs::write(path, text).expect("the file is written");
}

/// Writes a brief naming one queue item.
fn write_brief(folder: &Path, item: &str) {
    write(
        folder,
        "brief.md",
        &format!("---\nqueue_item: {item}\n---\n\nA brief.\n"),
    );
}

/// Creates the active change `001-a`, scoped to `src/**`, with its task.
fn change_a(root: &Path) -> PathBuf {
    let folder = root.join("openspec").join("changes").join("001-a");
    fs::create_dir_all(&folder).expect("the change folder is created");
    write_brief(&folder, "a");
    write(
        &folder,
        "proposal.md",
        "---\ntitle: P\n---\n\n## Goal\n\nA goal.\n",
    );
    write(
        &folder,
        "tasks/1.md",
        "---\ntitle: T\nscope: [\"src/**\"]\n---\n",
    );
    folder
}

/// Writes a dead marker with the given reason and body.
fn dead(folder: &Path, reason: &str, body: &str) {
    write(
        folder,
        ".run/dead/1.md",
        &format!("---\nreason: {reason}\n---\n{body}"),
    );
}

/// Writes a dead marker whose reason is `baseline_red`.
fn baseline_red(folder: &Path) {
    dead(folder, "baseline_red", "");
}

/// Writes a `change_verify_red` marker with no body.
fn verify_red_empty(folder: &Path) {
    dead(folder, "change_verify_red", "");
}

/// Writes a `change_verify_red` marker naming a test outside the scope.
fn verify_red_outside(folder: &Path) {
    dead(
        folder,
        "change_verify_red",
        "panicked at tests/out.rs:3:9\n",
    );
}

/// Writes a `change_verify_red` marker naming normalized outside paths.
fn verify_red_normalized(folder: &Path) {
    dead(
        folder,
        "change_verify_red",
        "at `./src/../tests/out.rs:3` and (tests/out.rs)\n",
    );
}

/// Writes a `change_verify_red` marker with one in-scope and one outside path.
fn verify_red_mixed(folder: &Path) {
    dead(
        folder,
        "change_verify_red",
        "error in src/in.rs:1 and tests/out.rs:2\n",
    );
}

/// Writes a `change_verify_red` marker naming a missing and an above-root path.
fn verify_red_gone(folder: &Path) {
    dead(
        folder,
        "change_verify_red",
        "see gone/x.rs and ../tests/out.rs\n",
    );
}

/// Writes a `change_verify_red` marker naming an absolute path.
fn verify_red_absolute(folder: &Path) {
    dead(folder, "change_verify_red", "/tmp/tests/out.rs failed\n");
}

/// Writes a blocked marker with a retry that kept the red verify output.
fn blocked_red(folder: &Path) {
    dead(folder, "blocked", "");
    write(
        folder,
        ".run/events/1.jsonl",
        "{\"type\":\"retry\",\"timestamp\":\"2026-10-17T10:00:00.000Z\",\"data\":{\"target\":\"1\",\"reason\":\"change_verify_red\",\"attempt\":2}}\n",
    );
    write(
        folder,
        ".run/dead/1.1.md",
        "---\nreason: change_verify_red\n---\npanicked at tests/out.rs:3:9\n",
    );
}

/// Writes a blocked marker without a retry event.
fn blocked_without_event(folder: &Path) {
    dead(folder, "blocked", "");
}

/// Writes a verify marker whose reason is not one of the red reasons.
fn verify_red_reason(folder: &Path) {
    dead(folder, "verify_red", "panicked at tests/out.rs:3:9\n");
}

/// Writes a regressed marker carrying a `change_verify_red` reason.
fn regressed(folder: &Path) {
    write(
        folder,
        ".run/regressed/1.md",
        "---\nreason: change_verify_red\n---\npanicked at tests/out.rs:3:9\n",
    );
}

/// Proves every row of "Failures that show a red default branch".
///
/// Covers: rust-plan/failures-that-show-a-red-default-branch
#[test]
fn failures_that_show_a_red_default_branch() {
    type Setup = fn(&Path);
    let rows: [(&str, Setup, Option<&str>); 11] = [
        ("baseline red", baseline_red, Some("baseline_red")),
        (
            "red verify output",
            verify_red_outside,
            Some("change_verify_red"),
        ),
        (
            "normalized outside paths",
            verify_red_normalized,
            Some("change_verify_red"),
        ),
        ("mixed paths", verify_red_mixed, None),
        ("above-root path", verify_red_gone, None),
        ("absolute path", verify_red_absolute, None),
        ("empty output", verify_red_empty, None),
        ("blocked after red", blocked_red, Some("blocked")),
        ("blocked without event", blocked_without_event, None),
        ("another reason", verify_red_reason, None),
        ("regressed target", regressed, None),
    ];
    for (name, setup, red_reason) in rows {
        let root = scratch(&format!("red_default_branch/{}", name.replace(' ', "_")));
        write(&root, "openspec/queue.md", QUEUE);
        write(&root, "src/in.rs", "in\n");
        write(&root, "tests/out.rs", "out\n");
        let folder = change_a(&root);
        setup(&folder);
        if let Some(reason) = red_reason {
            let expected = format!(
                "Queue planning is blocked by a red default branch:\n  - 001 1 ({reason}): osq retry 001 1"
            );
            match run_plan(&root, &["--next"]) {
                Err(FeatureError::Failed {
                    command, message, ..
                }) => assert_eq!(
                    (command.as_str(), message.as_str()),
                    ("plan", expected.as_str()),
                    "row {name}"
                ),
                other => panic!("row {name} expects a Failed error, got {other:?}"),
            }
            assert!(
                !root.join("openspec/changes/002-b").exists(),
                "row {name} writes no change folder"
            );
        } else {
            let text =
                run_plan(&root, &["--next"]).unwrap_or_else(|error| panic!("row {name}: {error}"));
            assert!(!text.is_empty(), "row {name} gives output");
            assert!(
                root.join("openspec/changes/002-b").is_dir(),
                "row {name} creates 002-b"
            );
        }
    }
}

/// Proves only the failure that shows a red default branch is named.
///
/// Covers: rust-plan/only-failures-that-show-a-red-default-branch-are-named
#[test]
fn only_red_failures_are_named() {
    let root = scratch("only_red_failures_are_named");
    write(&root, "openspec/queue.md", QUEUE);
    write(&root, "src/in.rs", "in\n");
    write(&root, "tests/out.rs", "out\n");
    let first = change_a(&root);
    baseline_red(&first);
    let old = root.join("openspec").join("changes").join("003-old");
    fs::create_dir_all(&old).expect("the old change folder is created");
    write_brief(&old, "old");
    write(
        &old,
        "proposal.md",
        "---\ntitle: P\n---\n\n## Goal\n\nA goal.\n",
    );
    write(&old, "tasks/1.md", "---\ntitle: T\n---\n");
    write(&old, ".run/dead/1.md", "---\nreason: crashed\n---\n");
    let expected = "Queue planning is blocked by a red default branch:\n  - 001 1 (baseline_red): osq retry 001 1";
    match run_plan(&root, &["--next"]) {
        Err(FeatureError::Failed {
            command, message, ..
        }) => assert_eq!((command.as_str(), message.as_str()), ("plan", expected)),
        other => panic!("only the red failure is named, got {other:?}"),
    }
}

/// Creates a red-check root with its source files and the change `001-a`.
fn red_root(name: &str) -> (PathBuf, PathBuf) {
    let root = scratch(name);
    write(&root, "openspec/queue.md", QUEUE);
    write(&root, "src/in.rs", "in\n");
    write(&root, "tests/out.rs", "out\n");
    let folder = change_a(&root);
    (root, folder)
}

/// Proves a blocked red verify whose output is inside the scope is not red.
///
/// Covers: rust-plan/failures-that-show-a-red-default-branch
#[test]
fn blocked_red_output_inside_scope_is_not_red() {
    let (root, folder) = red_root("blocked_red_inside_scope");
    dead(&folder, "blocked", "");
    write(
        &folder,
        ".run/events/1.jsonl",
        "{\"type\":\"retry\",\"timestamp\":\"2026-10-17T10:00:00.000Z\",\"data\":{\"target\":\"1\",\"reason\":\"change_verify_red\",\"attempt\":2}}\n",
    );
    write(
        &folder,
        ".run/dead/1.1.md",
        "---\nreason: change_verify_red\n---\nerror in src/in.rs:1\n",
    );
    let text = run_plan(&root, &["--next"]).expect("the in-scope output does not refuse");
    assert!(!text.is_empty(), "the row gives output");
    assert!(
        root.join("openspec/changes/002-b").is_dir(),
        "the row creates 002-b"
    );
}

/// Proves a normalized parent segment still names the outside file.
///
/// Covers: rust-plan/failures-that-show-a-red-default-branch
#[test]
fn normalized_parent_token_is_red() {
    let (root, folder) = red_root("normalized_parent_token");
    dead(
        &folder,
        "change_verify_red",
        "panicked at src/../tests/out.rs:1\n",
    );
    let expected = "Queue planning is blocked by a red default branch:\n  - 001 1 (change_verify_red): osq retry 001 1";
    match run_plan(&root, &["--next"]) {
        Err(FeatureError::Failed {
            command, message, ..
        }) => assert_eq!((command.as_str(), message.as_str()), ("plan", expected)),
        other => panic!("the normalized path is red, got {other:?}"),
    }
}

/// Proves a token that still holds `..` is dropped.
///
/// Covers: rust-plan/failures-that-show-a-red-default-branch
#[test]
fn unresolved_parent_token_is_not_red() {
    let (root, folder) = red_root("unresolved_parent_token");
    let name = root
        .file_name()
        .expect("the scratch root has a name")
        .to_string_lossy();
    dead(
        &folder,
        "change_verify_red",
        &format!("panicked at ../{name}/tests/out.rs:1\n"),
    );
    let text = run_plan(&root, &["--next"]).expect("the unresolved path does not refuse");
    assert!(!text.is_empty(), "the row gives output");
    assert!(
        root.join("openspec/changes/002-b").is_dir(),
        "the row creates 002-b"
    );
}

/// Runs `plan` with the given arguments.
fn run_plan(root: &Path, args: &[&str]) -> Result<String, FeatureError> {
    PlanFeature::new()
        .run(&Invocation::new(
            root,
            "plan",
            args.iter().map(|arg| (*arg).to_owned()).collect(),
        ))
        .map(|output| output.text)
}

/// Runs `plan --next --print` at the fixed time.
fn print_plan(root: &Path) -> String {
    PlanFeature::at(TIME)
        .run(&Invocation::new(
            root,
            "plan",
            vec!["--next".to_owned(), "--print".to_owned()],
        ))
        .expect("the row's plan succeeds")
        .text
}

/// Adds the two failing changes the prompt row lists.
fn add_failures(root: &Path) {
    let first = change_a(root);
    write(&first, "tasks/2.md", "---\ntitle: T2\n---\n");
    write(&first, ".run/dead/2.md", "---\nreason: crashed\n---\n");
    let old = root.join("openspec").join("changes").join("007-old");
    fs::create_dir_all(&old).expect("the old change folder is created");
    write_brief(&old, "old");
    write(
        &old,
        "proposal.md",
        "---\ntitle: P\n---\n\n## Goal\n\nA goal.\n",
    );
    write(&old, "tasks/1.md", "---\ntitle: T\n---\n");
    write(&old, "tasks/2.md", "---\ntitle: T2\n---\n");
    write(&old, ".run/regressed/1.md", "---\n---\n");
}

/// Proves every row of "Active failures in the prompt".
///
/// Covers: rust-plan/active-failures-in-the-prompt
#[test]
fn active_failures_in_the_prompt() {
    type Setup = fn(&Path);
    let rows: [(&str, Setup, &str); 2] = [
        ("none", no_changes, "\n\n"),
        (
            "two failures",
            add_failures,
            "\n\n## Active failures\n\nThese changes failed and wait for a retry; the item planned here does not need them.\n- 001 2 (crashed): osq retry 001 2\n- 007 1 (regressed): osq retry 007 1\n\n",
        ),
    ];
    for (name, setup, text) in rows {
        let root = scratch(&format!(
            "active_failures_prompt/{}",
            name.replace(' ', "_")
        ));
        write(&root, "openspec/queue.md", QUEUE);
        setup(&root);
        let before = entries(&root);
        let output = print_plan(&root);
        let folder = entries(&root)
            .into_iter()
            .find(|entry| !before.contains(entry))
            .expect("the row creates one change folder");
        let brief = fs::read_to_string(
            root.join("openspec")
                .join("changes")
                .join(folder)
                .join("brief.md"),
        )
        .expect("the brief reads");
        let needle = format!(
            "\n\n## Brief\n\n{}{}## This repository's record",
            brief.trim(),
            text
        );
        assert!(output.contains(&needle), "row {name} prompt sections");
    }
}

/// Adds no change folder.
fn no_changes(_root: &Path) {}

/// The direct entry names under the changes folder, sorted.
fn entries(root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join("openspec").join("changes")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}
