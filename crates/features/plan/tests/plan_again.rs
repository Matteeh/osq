//! Proves `plan <id>` writes an unapproved change's prompt again from its brief.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_feature_plan::PlanFeature;

/// The plan crate's test fixtures folder.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
}

/// Creates a scratch root for one test, removing any left-over folder.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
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
fn write(base: &Path, relative: &str, text: &str) {
    let path = base.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the file's parent is created");
    }
    fs::write(path, text).expect("the file is written");
}

/// Every file under one root with its bytes, keyed by its relative path.
fn tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    collect(root, root, &mut files);
    files
}

/// Appends every file under `folder` to `files`.
fn collect(base: &Path, folder: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(folder).expect("a folder is read") {
        let entry = entry.expect("an entry is read");
        let path = entry.path();
        if entry.file_type().expect("the entry type is read").is_dir() {
            collect(base, &path, files);
        } else {
            let relative = path.strip_prefix(base).expect("the path is under the root");
            files.insert(
                relative.to_path_buf(),
                fs::read(&path).expect("the file is read"),
            );
        }
    }
}

/// Runs `plan` with the given arguments.
fn run_plan(root: &Path, args: &[&str]) -> Result<Output, FeatureError> {
    PlanFeature::new().run(&Invocation::new(
        root,
        "plan",
        args.iter().map(|arg| (*arg).to_owned()).collect(),
    ))
}

/// Asserts `tree` holds the same files as `before` other than the prompt, and
/// that the prompt is `prompt`.
fn assert_only_prompt_changed(
    before: &BTreeMap<PathBuf, Vec<u8>>,
    after: &BTreeMap<PathBuf, Vec<u8>>,
    prompt: &Path,
    expected: &[u8],
) {
    let mut expected_before = before.clone();
    expected_before.remove(prompt);
    let mut actual_after = after.clone();
    let written = actual_after.remove(prompt);
    assert_eq!(actual_after, expected_before, "no other file changes");
    assert_eq!(
        written.as_deref(),
        Some(expected),
        "plan-prompt.md is rewritten"
    );
}

/// Proves "A plan prepared again".
///
/// Covers: rust-plan/a-plan-prepared-again
#[test]
fn a_plan_prepared_again() {
    let root = scratch("a_plan_prepared_again");
    copy_tree(&fixtures().join("plan-repo"), &root);
    let next_output = run_plan(&root, &["--next"])
        .expect("plan --next succeeds")
        .text;
    let folder = root.join("openspec").join("changes").join("005-beta");
    let prompt_path = folder.join("plan-prompt.md");
    let prompt_rel = Path::new("openspec/changes/005-beta/plan-prompt.md");
    let first_prompt = fs::read(&prompt_path).expect("the prompt reads");
    let expected_handoff = next_output.replace("next: unplanned", "next: unapproved");

    fs::write(&prompt_path, "old").expect("the prompt is overwritten");
    let before = tree(&root);
    let output = run_plan(&root, &["5"]).expect("plan 5 succeeds").text;
    assert_eq!(output, expected_handoff, "first handoff");
    assert_only_prompt_changed(&before, &tree(&root), prompt_rel, &first_prompt);

    fs::write(&prompt_path, "old").expect("the prompt is overwritten");
    let before = tree(&root);
    let output = run_plan(&root, &["005-beta", "--print"])
        .expect("plan 005-beta --print succeeds")
        .text;
    let mut expected_print = first_prompt.clone();
    expected_print.push(b'\n');
    assert_eq!(
        output.as_bytes(),
        expected_print.as_slice(),
        "printed prompt"
    );
    assert_eq!(tree(&root), before, "print changes no file");
    assert_eq!(
        fs::read(&prompt_path).expect("the prompt reads"),
        b"old",
        "print leaves old"
    );

    fs::write(&prompt_path, "old").expect("the prompt is overwritten");
    write(&root, ".claude/commands/osq-plan.md", "");
    let before = tree(&root);
    let output = run_plan(&root, &["5"]).expect("plan 5 succeeds").text;
    assert_eq!(
        output,
        format!("{expected_handoff}\nIn Claude Code, /osq-plan 005 does the same.\n"),
        "third handoff"
    );
    assert_only_prompt_changed(&before, &tree(&root), prompt_rel, &first_prompt);
}

/// Asserts a prompt holds the bare change's identity, no dependencies and its
/// brief.
fn assert_bare_prompt(prompt: &str) {
    assert!(
        prompt.contains("# Change: 009 - 009-bare"),
        "prompt title: {prompt}"
    );
    assert!(prompt.contains("Change ID: 009"), "prompt id: {prompt}");
    assert!(
        prompt.contains("Change Folder: 009-bare"),
        "prompt folder: {prompt}"
    );
    assert!(
        !prompt.contains("Landed dependencies:"),
        "prompt has no dependencies: {prompt}"
    );
    assert!(
        prompt.contains("### Goal\n\nBare."),
        "prompt has the brief: {prompt}"
    );
}

/// Proves "A plan without a readable proposal".
///
/// Covers: rust-plan/a-plan-without-a-readable-proposal
#[test]
fn a_plan_without_a_readable_proposal() {
    let root = scratch("a_plan_without_a_readable_proposal");
    write(
        &root,
        "openspec/changes/009-bare/brief.md",
        "### Goal\n\nBare.\n",
    );
    run_plan(&root, &["9"]).expect("plan 9 succeeds on a brief alone");
    let prompt_path = root
        .join("openspec")
        .join("changes")
        .join("009-bare")
        .join("plan-prompt.md");
    let prompt = fs::read_to_string(&prompt_path).expect("the prompt reads");
    assert_bare_prompt(&prompt);

    write(
        &root,
        "openspec/changes/009-bare/proposal.md",
        "---\ndepends_on: [\"77\", 3, \"x]\"]\n---\n## Goal\n\nBare.\n",
    );
    fs::write(&prompt_path, "old").expect("the prompt is overwritten");
    run_plan(&root, &["9"]).expect("plan 9 succeeds without a title");
    let prompt = fs::read_to_string(&prompt_path).expect("the prompt reads");
    assert_bare_prompt(&prompt);
}
