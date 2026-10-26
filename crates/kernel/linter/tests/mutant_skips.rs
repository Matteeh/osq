//! Source mutant-skip scan tests.

use osq_kernel_linter::{MutantSkip, ScanError, mutant_skips};
use std::path::PathBuf;

/// One row of the "Skips and their reasons" table.
struct SkipRow {
    /// The source text scanned as `a.rs`.
    source: &'static str,
    /// The expected skips, each as line and reason.
    skips: &'static [(usize, Option<&'static str>)],
}

/// The rows of the "Skips and their reasons" table.
const SKIP_ROWS: &[SkipRow] = &[
    SkipRow {
        source: "// equivalent mutant: x is always y.\n#[cfg_attr(docsrs, mutants::skip)]\nfn f() {}\n",
        skips: &[(2, Some("x is always y."))],
    },
    SkipRow {
        source: "/// Doc.\n///\n/// equivalent mutant: same value.\n#[cfg_attr(docsrs, mutants::skip)]\nfn f() {}\n",
        skips: &[(4, Some("same value."))],
    },
    SkipRow {
        source: "// equivalent mutant: r.\n#[inline]\n#[cfg_attr(docsrs, mutants::skip)]\nfn f() {}\n",
        skips: &[(3, Some("r."))],
    },
    SkipRow {
        source: "impl S {\n    // equivalent mutant: r.\n    #[mutants::skip]\n    fn f(&self) {}\n}\n",
        skips: &[(3, Some("r."))],
    },
    SkipRow {
        source: "/// Doc.\n#[cfg_attr(docsrs, mutants::skip)]\nfn f() {}\n",
        skips: &[(2, None)],
    },
    SkipRow {
        source: "// equivalent mutant: r.\n\n#[cfg_attr(docsrs, mutants::skip)]\nfn f() {}\n",
        skips: &[(3, None)],
    },
    SkipRow {
        source: "// equivalent mutant:\n#[mutants::skip]\nfn f() {}\n",
        skips: &[(2, None)],
    },
    SkipRow {
        source: "// Equivalent mutant: r.\n#[mutants::skip]\nfn f() {}\n",
        skips: &[(2, None)],
    },
    SkipRow {
        source: "#[cfg_attr(docsrs, doc(hidden))]\nfn f() {}\n",
        skips: &[],
    },
    SkipRow {
        source: "// mutants::skip\nfn f() -> &'static str { \"mutants::skip\" }\n",
        skips: &[],
    },
];

/// Builds the skip a row expects in `a.rs`.
fn expected_skip(line: usize, reason: Option<&str>) -> MutantSkip {
    MutantSkip {
        file: "a.rs".to_owned(),
        line,
        reason: reason.map(str::to_owned),
    }
}

/// Covers: rust-linter/skips-and-their-reasons
#[test]
fn skips_and_their_reasons() {
    for row in SKIP_ROWS {
        let result = mutant_skips("a.rs", row.source).expect("the source parses");
        let expected: Vec<MutantSkip> = row
            .skips
            .iter()
            .map(|&(line, reason)| expected_skip(line, reason))
            .collect();
        assert_eq!(expected, result, "source {:?}", row.source);
    }
}

/// Paths that are not exactly `mutants::skip`.
const NOT_SKIP_PATHS: &[&str] = &[
    "#[mutants]\nfn f() {}\n",
    "#[skip]\nfn f() {}\n",
    "#[other::skip]\nfn f() {}\n",
    "#[mutants::other]\nfn f() {}\n",
    "#[mutants::skip::more]\nfn f() {}\n",
    "#[cfg_attr(docsrs, other::skip)]\nfn f() {}\n",
    "#[cfg_attr(docsrs, mutants::other)]\nfn f() {}\n",
];

/// Covers: rust-linter/skips-and-their-reasons
#[test]
fn only_the_exact_mutants_skip_path_is_a_skip() {
    for source in NOT_SKIP_PATHS {
        let skips = mutant_skips("a.rs", source).expect("the source parses");
        assert!(skips.is_empty(), "source {source:?} gave {skips:?}");
    }
}

/// Covers: rust-linter/unparsable-skip-source
#[test]
fn unparsable_skip_source_is_a_parse_error() {
    let error = mutant_skips("a.rs", "fn main( {\n").expect_err("the source does not parse");
    match error {
        ScanError::Parse { path, line, .. } => {
            assert_eq!(PathBuf::from("a.rs"), path);
            assert!(line > 0, "the parser reports line {line}");
        }
        other => panic!("expected a parse error, got {other:?}"),
    }
}
