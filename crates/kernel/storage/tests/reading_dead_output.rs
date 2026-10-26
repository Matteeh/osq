//! Proves the dead marker output reader matches rust-storage's "Dead marker output".

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::read_dead_output;

/// The task every row reads.
const TASK: &str = "1";

/// The dead marker with a reason and a body.
const MARKER: &str = "---\nreason: change_verify_red\n---\nerror: one\n";

/// The dead marker with ANSI codes in its body.
const ANSI_MARKER: &str = "---\nreason: change_verify_red\n---\n\u{1b}[31merror\u{1b}[0m: red\n";

/// The dead marker with an empty body.
const EMPTY_MARKER: &str = "---\nreason: blocked\n---\n";

/// One row of the "Dead marker outputs" table.
struct Row {
    /// The scratch folder's suffix and the assertion's label.
    name: &'static str,
    /// The dead markers to write, as name and content.
    markers: &'static [(&'static str, &'static str)],
    /// The output the row expects.
    output: Option<&'static str>,
}

/// Every "Dead marker outputs" row, in the table's order.
const ROWS: &[Row] = &[
    Row {
        name: "no-marker",
        markers: &[],
        output: None,
    },
    Row {
        name: "marker-body",
        markers: &[("1.md", MARKER)],
        output: Some("error: one\n"),
    },
    Row {
        name: "marker-ansi",
        markers: &[("1.md", ANSI_MARKER)],
        output: Some("error: red\n"),
    },
    Row {
        name: "no-frontmatter",
        markers: &[("1.md", "no frontmatter\n")],
        output: Some("no frontmatter\n"),
    },
    Row {
        name: "empty-body",
        markers: &[("1.md", EMPTY_MARKER)],
        output: None,
    },
    Row {
        name: "retained-marker",
        markers: &[("1.1.md", MARKER)],
        output: None,
    },
    Row {
        name: "other-task",
        markers: &[("2.md", "---\nreason: change_verify_red\n---\nerror: two\n")],
        output: None,
    },
];

/// A fresh change folder under `CARGO_TARGET_TMPDIR`, named `name`.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dead_output")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the scratch change folder is created");
    folder
}

/// Writes the row's dead markers into `folder`.
fn write_markers(folder: &Path, markers: &[(&str, &str)]) {
    for (name, content) in markers {
        let dead = folder.join(".run").join("dead");
        fs::create_dir_all(&dead).expect("the dead folder is created");
        fs::write(dead.join(name), content).expect("the dead marker is written");
    }
}

/// Proves every row of the "Dead marker outputs" table.
///
/// Covers: rust-storage/dead-marker-outputs
#[test]
fn dead_marker_outputs() {
    for row in ROWS {
        let folder = scratch(row.name);
        write_markers(&folder, row.markers);
        let expected = row.output.map(str::to_owned);
        assert_eq!(read_dead_output(&folder, TASK), expected, "{}", row.name);
    }
}
