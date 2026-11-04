//! Source and workspace append-call scan tests.

use osq_kernel_linter::{AppendCall, ScanError, append_calls, workspace_append_calls};
use std::path::{Path, PathBuf};

/// One row of the "Append calls in source" table.
struct SourceRow {
    /// The source scanned, as the table writes it.
    source: &'static str,
    /// The lines expected, in source order.
    lines: &'static [usize],
}

/// The rows of the "Append calls in source" table.
const SOURCE_ROWS: &[SourceRow] = &[
    SourceRow {
        source: "fn f() { let _ = std::fs::OpenOptions::new().append(true).open(\"x\"); }\n",
        lines: &[1],
    },
    SourceRow {
        source: concat!(
            "fn f() {\n",
            "    let mut o = std::fs::OpenOptions::new();\n",
            "    o.append(true);\n",
            "}\n",
        ),
        lines: &[3],
    },
    SourceRow {
        source: "fn f() { let _ = std::fs::OpenOptions::new().append(false); }\n",
        lines: &[],
    },
    SourceRow {
        source: "fn f() { let _ = \"o.append(true)\"; }\n// o.append(true)\n",
        lines: &[],
    },
    SourceRow {
        source: "fn f() { v.append(&mut w); }\n",
        lines: &[],
    },
];

/// The expected calls of one row, all in `a.rs`.
fn calls(lines: &[usize]) -> Vec<AppendCall> {
    lines
        .iter()
        .map(|&line| AppendCall {
            file: "a.rs".to_owned(),
            line,
        })
        .collect()
}

/// Covers: rust-linter/append-calls-in-source
#[test]
fn append_calls_in_source() {
    for row in SOURCE_ROWS {
        let result = append_calls("a.rs", row.source).expect("the source parses");
        assert_eq!(calls(row.lines), result, "source {:?}", row.source);
    }
}

/// Covers: rust-linter/append-calls-in-source
#[test]
fn only_append_true_with_one_argument_is_a_call() {
    let source = concat!(
        "fn f() {\n",
        "    o.append();\n",
        "    o.append(true, false);\n",
        "    o.append(TRUE);\n",
        "    o.prepend(true);\n",
        "    o.append(true);\n",
        "}\n",
    );
    assert_eq!(
        calls(&[6]),
        append_calls("a.rs", source).expect("the source parses")
    );
}

/// Covers: rust-linter/append-calls-in-source
#[test]
fn unparsable_append_source_is_a_parse_error() {
    let error = append_calls("broken.rs", "fn main( {\n").expect_err("the source does not parse");
    match error {
        ScanError::Parse { path, line, .. } => {
            assert_eq!(PathBuf::from("broken.rs"), path);
            assert!(line > 0, "the parser reports line {line}");
        }
        other => panic!("expected a parse error, got {other:?}"),
    }
}

/// The fixture workspace's root.
fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/appends")
}

/// Covers: rust-linter/fixture-workspace-appends
#[test]
fn fixture_workspace_appends() {
    let expected = vec![AppendCall {
        file: "crates/other/src/lib.rs".to_owned(),
        line: 5,
    }];
    assert_eq!(
        expected,
        workspace_append_calls(&fixture_root()).expect("the fixture scans")
    );
}
