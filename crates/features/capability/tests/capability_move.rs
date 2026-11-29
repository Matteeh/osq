//! Proves the capability move against TypeScript's printed goldens and its
//! refusals.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Feature, FeatureError, Invocation};
use osq_feature_capability::CapabilityFeature;

/// The fixture project the moves read.
fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("move")
        .join("project")
}

/// The folder holding each case's golden text and change folder.
fn expected() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("move")
        .join("expected")
}

/// A fresh scratch root holding a copy of the fixture project.
fn scratch(name: &str) -> PathBuf {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("capability_move")
        .join(name);
    let _ = fs::remove_dir_all(&base);
    let root = base.join("project");
    copy_tree(&project(), &root);
    root
}

/// Copies a file or folder tree.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the target folder is created");
    for entry in fs::read_dir(from).expect("the source folder reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("the file is copied");
        }
    }
}

/// Runs `capability` against a root and gives its stdout text.
fn run(root: &Path, args: &[&str]) -> String {
    let args: Vec<String> = args
        .iter()
        .map(|argument| (*argument).to_string())
        .collect();
    CapabilityFeature::new()
        .run(&Invocation::new(root, "capability", args))
        .expect("the move succeeds")
        .text
}

/// Runs `capability` against a root and gives its failure.
fn run_err(root: &Path, args: &[&str]) -> FeatureError {
    let args: Vec<String> = args
        .iter()
        .map(|argument| (*argument).to_string())
        .collect();
    CapabilityFeature::new()
        .run(&Invocation::new(root, "capability", args))
        .expect_err("the move is refused")
}

/// True when the error is `capability failed: <message>`.
fn failed_with(error: &FeatureError, message: &str) -> bool {
    matches!(
        error,
        FeatureError::Failed {
            command,
            message: got,
            ..
        } if command == "capability" && got == message
    )
}

/// Every file under `folder`, relative to it, with its bytes.
fn files(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    collect(folder, folder, &mut found);
    found
}

/// Adds one folder's files to `found`.
fn collect(root: &Path, dir: &Path, found: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, found);
        } else {
            let relative = path
                .strip_prefix(root)
                .expect("the file is under its root")
                .to_string_lossy()
                .replace('\\', "/");
            found.insert(relative, fs::read(&path).expect("the file reads"));
        }
    }
}

/// Reads one golden's output text.
fn golden_output(case: &str) -> String {
    fs::read_to_string(expected().join(case).join("output.txt")).expect("the golden text reads")
}

/// Proves every row of "Moves match TypeScript".
///
/// Covers: rust-capability/moves-match-typescript
#[test]
fn moves_match_typescript() {
    let rename = scratch("rename");
    let output = run(&rename, &["rename", "gadgets", "widgets", "--change", "2"]);
    assert_eq!(output, golden_output("rename"));
    assert_eq!(
        files(&rename.join("openspec").join("changes").join("002-move")),
        files(&expected().join("rename").join("change"))
    );

    let again = scratch("rename_again");
    run(&again, &["rename", "gadgets", "widgets", "--change", "2"]);
    let output = run(
        &again,
        &["rename", "gadgets", "gizmos", "--change", "002-move"],
    );
    assert_eq!(output, golden_output("rename-again"));
    assert_eq!(
        files(&again.join("openspec").join("changes").join("002-move")),
        files(&expected().join("rename-again").join("change"))
    );

    let split = scratch("split");
    let output = run(
        &split,
        &["split", "gadgets", "--map", "split.yml", "--change", "2"],
    );
    assert_eq!(output, golden_output("split"));
    assert_eq!(
        files(&split.join("openspec").join("changes").join("002-move")),
        files(&expected().join("split").join("change"))
    );

    let split_all = scratch("split_all");
    let output = run(
        &split_all,
        &[
            "split",
            "gadgets",
            "--map",
            "split-all.yml",
            "--change",
            "2",
        ],
    );
    assert_eq!(output, golden_output("split-all"));
    assert_eq!(
        files(&split_all.join("openspec").join("changes").join("002-move")),
        files(&expected().join("split-all").join("change"))
    );
}

/// A scratch root whose living `gadgets` spec has no Code ownership requirement.
fn without_ownership(name: &str) -> PathBuf {
    let root = scratch(name);
    let spec = root
        .join("openspec")
        .join("specs")
        .join("gadgets")
        .join("spec.md");
    fs::write(
        &spec,
        "# gadgets Specification\n\n## Purpose\n\nGadgets.\n\n## Requirements\n\n### Requirement: Count\nThe system SHALL count every gadget.\n\n#### Scenario: Counts\n- **WHEN** a gadget is counted\n- **THEN** the count rises\n\n### Requirement: Price\nThe system SHALL price every gadget.\n\n#### Scenario: Prices\n- **WHEN** a gadget is priced\n- **THEN** its price is set\n\n### Requirement: Stock\nThe system SHALL stock every gadget.\n\n#### Scenario: Stocks\n- **WHEN** a gadget is stocked\n- **THEN** its stock is set\n",
    )
    .expect("the spec is written");
    root
}

/// Proves a move of a capability without Code ownership writes no ownership.
///
/// Covers: rust-capability/moves-match-typescript
#[test]
fn no_code_ownership_writes_none() {
    let rename = without_ownership("no_ownership_rename");
    run(&rename, &["rename", "gadgets", "widgets", "--change", "2"]);
    let widgets = fs::read_to_string(
        rename
            .join("openspec")
            .join("changes")
            .join("002-move")
            .join("specs")
            .join("widgets")
            .join("spec.md"),
    )
    .expect("the widgets delta reads");
    assert!(
        !widgets.contains("### Requirement: Code ownership"),
        "the widgets delta generated an ownership block"
    );

    let split = without_ownership("no_ownership_split");
    run(
        &split,
        &[
            "split",
            "gadgets",
            "--map",
            "split-all.yml",
            "--change",
            "2",
        ],
    );
    let gadgets = fs::read_to_string(
        split
            .join("openspec")
            .join("changes")
            .join("002-move")
            .join("specs")
            .join("gadgets")
            .join("spec.md"),
    )
    .expect("the gadgets delta reads");
    assert!(
        !gadgets.contains("### Requirement: Code ownership"),
        "the gadgets delta removed a Code ownership it never had"
    );
}

/// Proves a folder without a `spec.md` is not a living capability.
///
/// Covers: rust-capability/moves-match-typescript
#[test]
fn names_without_a_spec_are_new() {
    let root = scratch("names_without_spec");
    let notes = root.join("openspec").join("specs").join("notes2");
    fs::create_dir_all(&notes).expect("the notes folder is created");
    fs::write(notes.join("README.md"), "not a spec\n").expect("the readme is written");
    let output = run(&root, &["rename", "gadgets", "notes2", "--change", "2"]);
    assert!(
        output.contains("wrote specs/notes2/spec.md"),
        "the move wrote {output}"
    );
    assert!(
        root.join("openspec")
            .join("changes")
            .join("002-move")
            .join("specs")
            .join("notes2")
            .join("spec.md")
            .is_file(),
        "the new capability's delta is written"
    );
}

/// A refusal row's change to the scratch copy.
#[derive(Clone, Copy, Debug)]
enum Change {
    /// Nothing.
    None,
    /// The change folder is approved.
    Approved,
    /// A map file written at the project root.
    Map(&'static str, &'static str),
}

/// One row of "Move refusals".
#[derive(Clone, Copy, Debug)]
struct Refusal {
    /// The scratch copy's name.
    name: &'static str,
    /// The arguments the command takes.
    args: &'static [&'static str],
    /// The change made to the copy before the run.
    change: Change,
    /// The message the refusal carries.
    message: &'static str,
}

/// One row of "Move refusals".
fn row(
    name: &'static str,
    args: &'static [&'static str],
    change: Change,
    message: &'static str,
) -> Refusal {
    Refusal {
        name,
        args,
        change,
        message,
    }
}

/// The rows of "Move refusals".
fn refusals() -> Vec<Refusal> {
    let mut rows = first_rows().to_vec();
    rows.extend(second_rows());
    rows
}

/// The first half of "Move refusals".
fn first_rows() -> [Refusal; 8] {
    [
        row(
            "approved",
            &["rename", "gadgets", "widgets", "--change", "2"],
            Change::Approved,
            "change 002-move is approved; generate the move into an unapproved change",
        ),
        row(
            "no_living",
            &["rename", "ghosts", "widgets", "--change", "2"],
            Change::None,
            "capability ghosts has no living spec",
        ),
        row(
            "target_living",
            &["rename", "gadgets", "pricing", "--change", "2"],
            Change::None,
            "capability pricing already has a living spec",
        ),
        row(
            "bad_name",
            &["rename", "gadgets", "Widgets", "--change", "2"],
            Change::None,
            "Widgets is not a capability name; use lowercase words joined by -",
        ),
        row(
            "bad_old_name",
            &["rename", "Gadgets", "widgets", "--change", "2"],
            Change::None,
            "Gadgets is not a capability name; use lowercase words joined by -",
        ),
        row(
            "bad_target_name",
            &["split", "gadgets", "--map", "bad.yml", "--change", "2"],
            Change::Map(
                "bad.yml",
                "Counting: { purpose: P, source: [s], requirements: [Count] }\n",
            ),
            "Counting is not a capability name; use lowercase words joined by -",
        ),
        row(
            "empty_name",
            &["rename", "gadgets", "", "--change", "2"],
            Change::None,
            " is not a capability name; use lowercase words joined by -",
        ),
        row(
            "double_hyphen",
            &["rename", "gadgets", "a--b", "--change", "2"],
            Change::None,
            "a--b is not a capability name; use lowercase words joined by -",
        ),
    ]
}

/// The second half of "Move refusals".
fn second_rows() -> [Refusal; 6] {
    [
        row(
            "map_names_old",
            &["split", "gadgets", "--map", "bad.yml", "--change", "2"],
            Change::Map("bad.yml", "gadgets: { requirements: [Count] }\n"),
            "the map cannot name gadgets",
        ),
        row(
            "needs_purpose_source",
            &["split", "gadgets", "--map", "bad.yml", "--change", "2"],
            Change::Map(
                "bad.yml",
                "counting: { source: [s], requirements: [Count] }\n",
            ),
            "map entry counting needs purpose and source",
        ),
        row(
            "living_target_group",
            &["split", "gadgets", "--map", "bad.yml", "--change", "2"],
            Change::Map("bad.yml", "pricing: { group: g, requirements: [Count] }\n"),
            "map entry pricing already has a living spec; leave out purpose, group and source",
        ),
        row(
            "living_target_purpose",
            &["split", "gadgets", "--map", "bad.yml", "--change", "2"],
            Change::Map(
                "bad.yml",
                "pricing: { purpose: P, requirements: [Count] }\n",
            ),
            "map entry pricing already has a living spec; leave out purpose, group and source",
        ),
        row(
            "living_target_source",
            &["split", "gadgets", "--map", "bad.yml", "--change", "2"],
            Change::Map(
                "bad.yml",
                "pricing: { source: [s], requirements: [Count] }\n",
            ),
            "map entry pricing already has a living spec; leave out purpose, group and source",
        ),
        row(
            "missing_requirement",
            &["split", "gadgets", "--map", "bad.yml", "--change", "2"],
            Change::Map(
                "bad.yml",
                "counting: { purpose: P, source: [s], requirements: [Ghost] }\n",
            ),
            "gadgets has no requirement \"Ghost\"",
        ),
    ]
}

/// Applies a refusal row's change to its scratch copy.
fn apply_change(root: &Path, change: Change) {
    match change {
        Change::None => {}
        Change::Approved => {
            let folder = root.join("openspec").join("changes").join("002-move");
            fs::create_dir_all(folder.join(".run")).expect("the run folder is created");
            fs::write(folder.join(".run").join("approved"), "sha256:ab\n")
                .expect("the marker is written");
        }
        Change::Map(name, text) => {
            fs::write(root.join(name), text).expect("the map is written");
        }
    }
}

/// Proves every row of "Move refusals".
///
/// Covers: rust-capability/move-refusals
#[test]
fn move_refusals() {
    for row in refusals() {
        let root = scratch(row.name);
        apply_change(&root, row.change);
        let before = files(&root);
        let error = run_err(&root, row.args);
        assert!(
            failed_with(&error, row.message),
            "{} gave {error}",
            row.name
        );
        assert_eq!(files(&root), before, "{} wrote a file", row.name);
    }
}

/// Proves a proposal without frontmatter is refused before any write.
///
/// Covers: rust-capability/move-refusals
#[test]
fn a_proposal_without_frontmatter_writes_nothing() {
    let root = scratch("no_frontmatter");
    let proposal = root
        .join("openspec")
        .join("changes")
        .join("002-move")
        .join("proposal.md");
    fs::write(&proposal, "no frontmatter\n").expect("the proposal is written");
    let before = files(&root);
    let error = run_err(&root, &["rename", "gadgets", "widgets", "--change", "2"]);
    assert!(
        failed_with(&error, "proposal.md has no frontmatter"),
        "the error was {error}"
    );
    assert_eq!(files(&root), before, "the refusal wrote a file");
}

/// Proves "Missing map file".
///
/// Covers: rust-capability/missing-map-file
#[test]
fn missing_map_file() {
    let root = scratch("missing_map");
    let before = files(&root);
    let error = run_err(
        &root,
        &["split", "gadgets", "--map", "missing.yml", "--change", "2"],
    );
    assert!(
        matches!(
            error,
            FeatureError::Failed {
                ref command,
                ref message,
                ..
            } if command == "capability" && message.contains("missing.yml")
        ),
        "the error was {error}"
    );
    assert_eq!(files(&root), before, "the refusal wrote a file");
}
