//! Proves a proposal's `land` and `try` keys add the land lines after `Approval:`.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Feature, Invocation};
use osq_feature_show::ShowFeature;

/// The fixture project every case copies.
fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/show-project")
}

/// `001`'s proposal inside a fixture copy.
const PROPOSAL: &str = "openspec/changes/001-active/proposal.md";

/// One "Land lines" row: the frontmatter lines and the lines they insert.
struct Row {
    /// The frontmatter lines the row adds to `001`'s proposal.
    lines: &'static str,
    /// The lines the row inserts after `Approval:`.
    inserted: &'static str,
}

/// The three rows of "Land lines".
fn rows() -> [Row; 3] {
    [
        Row {
            lines: "land: manual\ntry: pnpm preview\n",
            inserted: "Land: manual\nTry: pnpm preview",
        },
        Row {
            lines: "land: auto\n",
            inserted: "Land: auto",
        },
        Row {
            lines: "try: pnpm preview\n",
            inserted: "Land: auto\nTry: pnpm preview",
        },
    ]
}

/// Creates a fresh scratch copy of the fixture.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("show_land_mode")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    copy_dir(&fixture(), &root);
    root
}

/// Adds frontmatter lines to a fresh copy of `001`'s proposal.
fn write_proposal(root: &Path, lines: &str) {
    let original = fs::read_to_string(fixture().join(PROPOSAL)).expect("the proposal reads");
    let text = original.replacen("---\n", &format!("---\n{lines}"), 1);
    fs::write(root.join(PROPOSAL), text).expect("the proposal is written");
}

/// Runs show with the arguments on a root.
fn run(root: &Path, args: &[&str]) -> String {
    ShowFeature
        .run(&Invocation::new(
            root,
            "show",
            args.iter().map(|arg| (*arg).to_owned()).collect(),
        ))
        .expect("the change is shown")
        .text
}

/// Inserts the row's lines after the golden's `Approval:` line.
fn expected(inserted: &str) -> String {
    include_str!("fixtures/golden/active-001.txt").replacen(
        "Approval: unapproved\n",
        &format!("Approval: unapproved\n{inserted}\n"),
        1,
    )
}

/// Proves every "Land lines" row inserts its lines after `Approval:`.
///
/// Covers: rust-show/land-lines
#[test]
fn land_lines() {
    for row in rows() {
        let root = scratch("land-lines");
        write_proposal(&root, row.lines);
        assert_eq!(run(&root, &["1"]), expected(row.inserted), "{}", row.lines);
    }
}

/// Proves a proposal with neither key prints TypeScript's text unchanged.
#[test]
fn no_land_keys_print_no_land_line() {
    let root = scratch("no-keys");
    assert_eq!(
        run(&root, &["1"]),
        include_str!("fixtures/golden/active-001.txt")
    );
}

/// Proves `try` alone and an invalid `land` both use the config's default mode.
#[test]
fn land_default_fills_an_absent_or_invalid_mode() {
    let rows = [
        ("try: pnpm preview\n", "Land: manual\nTry: pnpm preview"),
        ("land: later\n", "Land: manual"),
    ];
    for (lines, inserted) in rows {
        let root = scratch("default");
        fs::write(root.join("osq.toml"), "[land]\ndefault = \"manual\"\n")
            .expect("the config is written");
        write_proposal(&root, lines);
        assert_eq!(run(&root, &["1"]), expected(inserted), "{lines}");
    }
}

/// Proves `show --json` stays the same when the proposal sets both keys.
#[test]
fn json_does_not_change() {
    let root = scratch("json");
    let before = run(&root, &["1", "--json"]);
    write_proposal(&root, "land: manual\ntry: pnpm preview\n");
    assert_eq!(run(&root, &["1", "--json"]), before);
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
