//! Proves the project rules block the specs kernel renders for init and lint.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_specs::{read_decisions, render_rules_block};

/// The proposed system-wide ADR one row writes.
const PROPOSED: &str = "---\nstatus: proposed\napplies_to: all\nrule: A.\n---\n# 001. A\n";
/// The accepted capability-only ADR one row writes.
const CAPABILITY: &str = "---\nstatus: accepted\napplies_to: [alpha]\nrule: B.\n---\n# 002. B\n";
/// The first accepted system-wide ADR one row writes.
const FIRST: &str = "---\nstatus: accepted\napplies_to: all\nrule: A.\n---\n# 001. A\n";
/// The second accepted system-wide ADR one row writes.
const SECOND: &str = "---\nstatus: accepted\napplies_to: all\nrule: C.\n---\n# 003. C\n";

/// One row of "Rendered rules blocks".
struct Row {
    /// The row's name and its scratch folder.
    name: &'static str,
    /// The decision files written in the root.
    files: &'static [(&'static str, &'static str)],
    /// The block the row expects, or none.
    text: Option<&'static str>,
}

/// The rows of "Rendered rules blocks", in table order.
const ROWS: &[Row] = &[
    Row {
        name: "rendered-rules-none",
        files: &[],
        text: None,
    },
    Row {
        name: "rendered-rules-proposed",
        files: &[("decisions/001-a.md", PROPOSED)],
        text: None,
    },
    Row {
        name: "rendered-rules-capability",
        files: &[("decisions/002-b.md", CAPABILITY)],
        text: None,
    },
    Row {
        name: "rendered-rules-two",
        files: &[
            ("decisions/001-a.md", FIRST),
            ("decisions/003-c.md", SECOND),
        ],
        text: Some(
            "<!-- OSQ:RULES:START -->\n## Project rules\n\n- A. ADR 001\n- C. ADR 003\n\
             <!-- OSQ:RULES:END -->",
        ),
    },
];

/// A fresh empty scratch folder for one row.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("rendered-rules-block")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Proves every row of "Rendered rules blocks" in its own scratch root.
///
/// Covers: rust-specs/rendered-rules-blocks
#[test]
fn rendered_rules_blocks() {
    for row in ROWS {
        let root = scratch(row.name);
        for (path, text) in row.files {
            write(&root.join(path), text);
        }
        let records = read_decisions(&root, Path::new("decisions"), Path::new("openspec"));
        let actual = render_rules_block(&records);
        assert_eq!(row.text.map(str::to_owned), actual, "row {}", row.name);
    }
}
