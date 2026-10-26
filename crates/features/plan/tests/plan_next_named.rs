//! Proves the named `plan --next <slug>` items and their refusals.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Feature, FeatureError, Invocation};
use osq_feature_plan::PlanFeature;

/// The three-item queue every row uses.
const QUEUE: &str = "## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n";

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

/// Creates a folder under the changes folder with a brief naming one item.
fn folder(root: &Path, name: &str, item: &str) -> PathBuf {
    let folder = root.join("openspec").join("changes").join(name);
    fs::create_dir_all(&folder).expect("the change folder is created");
    write(
        &folder,
        "brief.md",
        &format!("---\nqueue_item: {item}\n---\n\nA brief.\n"),
    );
    folder
}

/// Creates an active change folder with a proposal and first task.
fn active(root: &Path, name: &str, item: &str) -> PathBuf {
    let folder = folder(root, name, item);
    write(
        &folder,
        "proposal.md",
        "---\ntitle: P\n---\n\n## Goal\n\nA goal.\n",
    );
    write(&folder, "tasks/1.md", "---\ntitle: T\n---\n");
    folder
}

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

/// Adds no change folder.
fn none(_root: &Path) {}

/// Adds one active unapproved change.
fn active_a(root: &Path) {
    let _ = active(root, "001-a", "a");
}

/// Adds one rejected change.
fn rejected_a(root: &Path) {
    let _ = folder(root, "rejected/001-a", "a");
}

/// The exact result one row of the scenario gives.
enum Expected {
    /// A new folder and the queue item its brief names.
    Folder(&'static str, &'static str),
    /// The message of a failed `plan` command.
    Failed(&'static str),
}

/// Proves every row of "Named next items".
///
/// Covers: rust-plan/named-next-items
#[test]
fn named_next_items() {
    type Setup = fn(&Path);
    let rows: [(&str, &[&str], Setup, Expected); 7] = [
        (
            "plain named item",
            &["--next", "c"],
            none,
            Expected::Folder("001-c", "c"),
        ),
        (
            "printed named item",
            &["--next", "c", "--print"],
            none,
            Expected::Folder("001-c", "c"),
        ),
        (
            "missing item",
            &["--next", "missing"],
            none,
            Expected::Failed("Queue item \"missing\" is not in the queue."),
        ),
        (
            "item already planned",
            &["--next", "a"],
            active_a,
            Expected::Failed("Queue item \"a\" already has change 001 (planned)."),
        ),
        (
            "item waiting on another",
            &["--next", "b"],
            none,
            Expected::Failed("Queue item \"b\" is waiting on a."),
        ),
        (
            "rejected without replan",
            &["--next", "a"],
            rejected_a,
            Expected::Failed(
                "Queue item \"a\" has 1 rejected attempt(s) and no active plan. Re-run with --replan to create a new attempt.",
            ),
        ),
        (
            "rejected with replan",
            &["--next", "a", "--replan"],
            rejected_a,
            Expected::Folder("002-a", "a"),
        ),
    ];
    for (name, args, setup, expected) in rows {
        let root = scratch(&format!("named_next_items/{}", name.replace(' ', "_")));
        write(&root, "openspec/queue.md", QUEUE);
        setup(&root);
        let before = entries(&root);
        assert_row(name, &root, args, &before, &expected);
    }
}

/// Runs one row and checks its folder or refusal.
fn assert_row(name: &str, root: &Path, args: &[&str], before: &[String], expected: &Expected) {
    match expected {
        Expected::Folder(folder, item) => {
            let text = run_plan(root, args).unwrap_or_else(|error| panic!("row {name}: {error}"));
            assert!(!text.is_empty(), "row {name} gives output");
            let path = root.join("openspec").join("changes").join(folder);
            assert!(path.is_dir(), "row {name} creates {folder}");
            let brief = fs::read_to_string(path.join("brief.md")).expect("the brief reads");
            assert_eq!(
                osq_kernel_storage::frontmatter_string(&brief, "queue_item").as_deref(),
                Some(*item),
                "row {name} queue_item"
            );
        }
        Expected::Failed(message) => {
            match run_plan(root, args) {
                Err(FeatureError::Failed {
                    command,
                    message: actual,
                    ..
                }) => assert_eq!(
                    (command.as_str(), actual.as_str()),
                    ("plan", *message),
                    "row {name}"
                ),
                other => panic!("row {name} expects a Failed error, got {other:?}"),
            }
            assert_eq!(entries(root), before, "row {name} writes no change folder");
        }
    }
}
