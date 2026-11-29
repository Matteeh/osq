//! Proves the generated proposal edit against TypeScript's printed goldens.

use std::fs;
use std::path::{Path, PathBuf};

use osq_feature_capability::{
    ProposalCreate, ProposalEdit, ProposalKind, edit_generated_proposal, read_generated_names,
};

/// The folder holding the inputs, the goldens and the script that printed them.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("proposal-edit")
}

/// Reads one fixture file as text.
fn read(name: &str) -> String {
    fs::read_to_string(fixtures().join(name)).expect("the fixture reads")
}

/// The rename edit of "Proposal edits match TypeScript".
fn rename_edit() -> ProposalEdit {
    ProposalEdit {
        kind: ProposalKind::Rename,
        from: "gadgets".to_string(),
        to: vec!["widgets".to_string()],
        creates: vec![ProposalCreate {
            name: "widgets".to_string(),
            group: "inventory".to_string(),
        }],
        written: vec![
            "specs/gadgets/spec.md".to_string(),
            "specs/widgets/osq.yml".to_string(),
            "specs/widgets/spec.md".to_string(),
        ],
        naming: vec![
            "osq.config.ts".to_string(),
            "tests/gadgets.test.ts".to_string(),
        ],
    }
}

/// The split edit of "Proposal edits match TypeScript".
fn split_edit() -> ProposalEdit {
    ProposalEdit {
        kind: ProposalKind::Split,
        from: "a".to_string(),
        to: vec!["b".to_string(), "c".to_string()],
        creates: vec![
            ProposalCreate {
                name: "b".to_string(),
                group: "g2".to_string(),
            },
            ProposalCreate {
                name: "c".to_string(),
                group: "ungrouped".to_string(),
            },
        ],
        written: vec!["specs/a/spec.md".to_string()],
        naming: Vec::new(),
    }
}

/// The rename-again edit of "Proposal edits match TypeScript".
fn again_edit() -> ProposalEdit {
    ProposalEdit {
        kind: ProposalKind::Rename,
        from: "a".to_string(),
        to: vec!["c".to_string()],
        creates: vec![ProposalCreate {
            name: "c".to_string(),
            group: "ungrouped".to_string(),
        }],
        written: vec!["specs/a/spec.md".to_string()],
        naming: Vec::new(),
    }
}

/// Proves every row of "Proposal edits match TypeScript", byte for byte.
///
/// Covers: rust-capability/proposal-edits-match-typescript
#[test]
fn proposal_edits_match_typescript() {
    let cases = [
        ("input-rename.md", "output-rename.md", rename_edit()),
        ("input-split.md", "output-split.md", split_edit()),
        ("input-empty-body.md", "output-empty-body.md", again_edit()),
    ];
    for (input, golden, edit) in cases {
        let edited = edit_generated_proposal(&read(input), &edit).expect("the proposal edits");
        assert_eq!(edited, read(golden), "golden: {golden}");
    }
    let error = edit_generated_proposal("no frontmatter", &rename_edit())
        .expect_err("the proposal is refused");
    assert_eq!(error, "proposal.md has no frontmatter");
}

/// Proves "Other frontmatter lines are kept".
///
/// Covers: rust-capability/other-frontmatter-lines-are-kept
#[test]
fn other_frontmatter_lines_are_kept() {
    let title = "T".repeat(120);
    let content = format!(
        "---\ntitle: {title}\nfeatures:\n  reads: [a, b]\n# note\n---\n## Goal\n\nShip it.\n"
    );
    let edited = edit_generated_proposal(&content, &rename_edit()).expect("the proposal edits");
    let prefix = format!(
        "---\ntitle: {title}\nfeatures:\n  reads: [a, b]\n# note\ngenerated:\n  kind: rename\n  from: gadgets\n  to:\n    - widgets\ncreates:\n  - name: widgets\n    group: inventory\n"
    );
    assert!(edited.starts_with(&prefix), "edited: {edited}");
}

/// Proves an existing `creates` mapping stays and its block stops at the next
/// frontmatter key.
///
/// Covers: rust-capability/proposal-edits-match-typescript
#[test]
fn existing_creates_entry_is_kept() {
    let content =
        "---\ntitle: T\ncreates:\n  - name: keep\n    group: k\nfeatures:\n  reads: [a]\n---\n";
    let edited = edit_generated_proposal(content, &again_edit()).expect("the proposal edits");
    let expected = r"---
title: T
creates:
  - name: keep
    group: k
  - name: c
    group: ungrouped
features:
  reads: [a]
generated:
  kind: rename
  from: a
  to:
    - c
---
## Generated

`osq capability rename` wrote these files; run it again instead of editing them:

- `specs/a/spec.md`

Files outside the specs that name a, for this change's tasks:

None
";
    assert_eq!(edited, expected);
}

/// Proves every row of "Generated names".
///
/// Covers: rust-capability/generated-names
#[test]
fn generated_names() {
    let cases = [
        (
            "---\ngenerated:\n  kind: split\n  from: a\n  to:\n    - b\n    - c\n---\n",
            vec!["a", "b", "c"],
        ),
        ("---\ngenerated: rename\n---\n", Vec::new()),
        ("---\ntitle: T\n---\n", Vec::new()),
        ("no frontmatter", Vec::new()),
    ];
    for (proposal, names) in cases {
        assert_eq!(
            read_generated_names(proposal),
            names,
            "proposal: {proposal:?}"
        );
    }
}
