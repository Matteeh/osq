//! Source and workspace state-name scan tests.

use osq_kernel_linter::{
    ScanError, StateName, StateNameGrowth, state_name_growth, state_names, workspace_state_names,
};
use std::path::{Path, PathBuf};

/// One row of the "State names in source" table.
struct SourceRow {
    /// The source scanned, as the table writes it.
    source: &'static str,
    /// The lines expected, in source order.
    lines: &'static [usize],
}

/// The rows of the "State names in source" table.
const SOURCE_ROWS: &[SourceRow] = &[
    SourceRow {
        source: "fn f() { p.join(\".run\"); }\n",
        lines: &[1],
    },
    SourceRow {
        source: "fn f() {\n    p.join(\".run/approved\");\n}\n",
        lines: &[2],
    },
    SourceRow {
        source: "fn f() { format!(\"{archive}/.run/base\"); }\n",
        lines: &[1],
    },
    SourceRow {
        source: "const A: &str = r\"see `.run/events`\";\n",
        lines: &[1],
    },
    SourceRow {
        source: concat!(
            "fn f() {\n",
            "    p.join(\"change.jsonl\");\n",
            "    p.join(\"plan.jsonl\");\n",
            "}\n",
        ),
        lines: &[2, 3],
    },
    SourceRow {
        source: "fn f() { p.join(format!(\"{task}.jsonl\")); }\n",
        lines: &[1],
    },
    SourceRow {
        source: "fn f() { g(\"planner.jsonl\", \"validator.jsonl\"); }\n",
        lines: &[1, 1],
    },
    SourceRow {
        source: "fn f() { p.join(\"osq-trees.jsonl\"); }\n",
        lines: &[],
    },
    SourceRow {
        source: "fn f() { p.join(\"task.run\"); wake.run(1); }\n",
        lines: &[],
    },
    SourceRow {
        source: "/// Reads `.run/approved`.\nfn f() {} // .run\n",
        lines: &[],
    },
    SourceRow {
        source: "#![doc = \".run\"]\n#[path = \".run/a.rs\"]\nmod a;\n",
        lines: &[],
    },
    SourceRow {
        source: "const A: [&str; 1] = [\".run\"];\n",
        lines: &[1],
    },
    SourceRow {
        source: "fn f() { vec![\".run\"]; }\n",
        lines: &[1],
    },
    SourceRow {
        source: "fn f() { p.join(format!(\".{}\", \"run\")).join(\"archive-tried\"); }\n",
        lines: &[1],
    },
    SourceRow {
        source: concat!(
            "fn f() {\n",
            "    g(\"archive-specs.json\", \"autopilot-stop.md\");\n",
            "    g(\"delivery.lock\", \"paused.md\");\n",
            "    g(\"plan-run.json\", \"stacked-on\");\n",
            "}\n",
        ),
        lines: &[2, 2, 3, 3, 4, 4],
    },
    SourceRow {
        source: "fn f() { g(\"archive-stopped\", \"paused\"); }\n",
        lines: &[],
    },
];

/// The expected names of one row, all in `a.rs`.
fn names(lines: &[usize]) -> Vec<StateName> {
    lines
        .iter()
        .map(|&line| StateName {
            file: "a.rs".to_owned(),
            line,
        })
        .collect()
}

/// Covers: rust-linter/state-names-in-source
#[test]
fn state_names_in_source() {
    for row in SOURCE_ROWS {
        let result = state_names("a.rs", row.source).expect("the source is tokens");
        assert_eq!(names(row.lines), result, "source {:?}", row.source);
    }
}

/// Covers: rust-linter/state-names-in-source
#[test]
fn word_characters_bound_the_word() {
    for source in [
        "fn f() { p.join(\"foo_.run\"); }\n",
        "fn f() { p.join(\"foo-.run\"); }\n",
        "fn f() { p.join(\"1.run\"); }\n",
    ] {
        assert_eq!(
            Vec::<StateName>::new(),
            state_names("a.rs", source).expect("the source is tokens"),
            "source {source:?}"
        );
    }
}

/// Covers: rust-linter/state-names-in-broken-source
#[test]
fn unparsable_state_source_is_a_parse_error() {
    let error =
        state_names("a.rs", "fn f() {\n    \"open\n").expect_err("the source is not tokens");
    match error {
        ScanError::Parse { path, .. } => assert_eq!(PathBuf::from("a.rs"), path),
        other => panic!("expected a parse error, got {other:?}"),
    }
}

/// The fixture workspace's root.
fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/state-names")
}

/// Covers: rust-linter/fixture-workspace-state-names
#[test]
fn fixture_workspace_state_names() {
    let expected = vec![
        StateName {
            file: "crates/other/src/deep/marker.rs".to_owned(),
            line: 4,
        },
        StateName {
            file: "crates/other/src/lib.rs".to_owned(),
            line: 4,
        },
        StateName {
            file: "crates/other/src/lib.rs".to_owned(),
            line: 6,
        },
    ];
    assert_eq!(
        expected,
        workspace_state_names(&fixture_root()).expect("the fixture scans")
    );
}

/// The names the growth cases use, out of order and with a repeated file.
fn growth_names() -> Vec<StateName> {
    vec![
        StateName {
            file: "crates/b/src/two.rs".to_owned(),
            line: 1,
        },
        StateName {
            file: "crates/b/src/one.rs".to_owned(),
            line: 1,
        },
        StateName {
            file: "crates/a/src/lib.rs".to_owned(),
            line: 1,
        },
        StateName {
            file: "crates/b/src/one.rs".to_owned(),
            line: 2,
        },
    ]
}

/// Builds an expected growth finding.
fn finding(member: &str, files: &[&str], accepted: usize) -> StateNameGrowth {
    StateNameGrowth {
        member: member.to_owned(),
        files: files.iter().map(|file| (*file).to_owned()).collect(),
        accepted,
    }
}

/// Covers: rust-linter/growth-per-crate
#[test]
fn growth_per_crate() {
    let names = growth_names();
    assert_eq!(
        Vec::<StateNameGrowth>::new(),
        state_name_growth(&names, &[("crates/a", 1), ("crates/b", 2)])
    );
    assert_eq!(
        Vec::<StateNameGrowth>::new(),
        state_name_growth(&names, &[("crates/a", 5), ("crates/b", 2), ("crates/c", 1)])
    );

    let b = finding(
        "crates/b",
        &["crates/b/src/one.rs", "crates/b/src/two.rs"],
        1,
    );
    assert_eq!(
        vec![b.clone()],
        state_name_growth(&names, &[("crates/a", 1), ("crates/b", 1)])
    );
    assert_eq!(
        vec![finding("crates/a", &["crates/a/src/lib.rs"], 0), b.clone(),],
        state_name_growth(&names, &[("crates/b", 1)])
    );
    assert_eq!(
        "crates/b: 2 files name osq's state and 1 may; reach it through osq-kernel-storage: crates/b/src/one.rs, crates/b/src/two.rs",
        b.to_string()
    );
    assert_eq!(
        "crates/a: 1 files name osq's state and 0 may; reach it through osq-kernel-storage: crates/a/src/lib.rs",
        finding("crates/a", &["crates/a/src/lib.rs"], 0).to_string()
    );
}
