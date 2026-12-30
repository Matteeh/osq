//! Proves the report feature's name, commands and argument errors.

use std::path::{Path, PathBuf};

use osq_core::{Access, Command, CommandGroup, CommandTool, Feature, Invocation};
use osq_feature_report::ReportFeature;

/// The `history` fixture every argument case runs against.
fn history_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/history")
}

/// Proves the feature's name and its two commands.
///
/// Covers: rust-report/report-feature-commands
#[test]
fn report_feature_commands() {
    let feature = ReportFeature;
    assert_eq!(feature.name(), "report");
    let commands = feature.commands();
    assert_eq!(commands.len(), 2);
    assert_eq!(
        commands,
        vec![
            Command::new(
                "report",
                "display delivery metrics and task completion report",
                "[--json]",
            )
            .in_group(CommandGroup::Inspection)
            .with_option("--json", "output report as raw JSON")
            .with_access(Access::Read),
            Command::new(
                "query",
                "run one read-only SELECT over the osq history tables",
                "[--json] [select]",
            )
            .in_group(CommandGroup::Inspection)
            .with_argument("[select]", "the read-only SELECT to run")
            .with_option("--json", "print the rows as a JSON array of objects")
            .with_access(Access::Read)
            .as_tool(
                CommandTool::new("Run one read-only SELECT over the osq history tables")
                    .with_optional_input("select", "the SELECT; without it, the tables are listed"),
            ),
        ]
    );
    assert_eq!(commands[0].name, "report");
    assert_eq!(
        commands[0].summary,
        "display delivery metrics and task completion report"
    );
    assert_eq!(commands[0].usage, "[--json]");
    assert_eq!(commands[1].name, "query");
    assert_eq!(
        commands[1].summary,
        "run one read-only SELECT over the osq history tables"
    );
    assert_eq!(commands[1].usage, "[--json] [select]");
}

/// Proves every argument-error row and that none writes a file.
///
/// Covers: rust-report/query-argument-errors
#[test]
fn query_argument_errors() {
    let root = history_root();
    for args in [
        vec!["a".to_owned(), "b".to_owned()],
        vec!["--json".to_owned(), "a".to_owned(), "b".to_owned()],
    ] {
        let result = ReportFeature.run(&Invocation::new(&root, "query", args));
        assert_eq!(
            result.expect_err("two selects fail").to_string(),
            "usage of query: expected at most one select, got 2 arguments"
        );
    }
    let result = ReportFeature.run(&Invocation::new(&root, "summary", Vec::new()));
    assert_eq!(
        result.expect_err("an unknown command fails").to_string(),
        "unknown command: summary"
    );
    assert!(
        !root.join(".osq").exists(),
        "an argument error writes no file"
    );
}
