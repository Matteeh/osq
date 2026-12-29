//! Proves the history query's table list, values, refusals, cache and failures.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{
    HISTORY_TABLES, HistoryQueryError, HistoryRows, HistoryValue, query_history,
};

/// A fresh scratch project with one archived change `001-first` titled `First`.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    let change = root.join("openspec/changes/archive/001-first");
    fs::create_dir_all(&change).expect("create the archived change folder");
    fs::write(
        change.join("proposal.md"),
        "---\ntitle: First\n---\n## Goal\n\nDo first.\n",
    )
    .expect("write the proposal");
    root
}

/// Runs one select on a fresh scratch project.
fn query(name: &str, select: &str) -> Result<HistoryRows, HistoryQueryError> {
    let root = scratch(name);
    query_history(&root, select)
}

/// Proves the sixteen table names, their order and each one's columns.
///
/// Covers: rust-storage/history-table-list
#[test]
fn history_table_list() {
    let expected_names = [
        "changes",
        "requirements",
        "tasks",
        "dead_attempts",
        "disclosures",
        "notices",
        "validator_runs",
        "validator_findings",
        "focused_runs",
        "mutation_picks",
        "mutation_survivors",
        "link_findings",
        "task_outcomes",
        "pauses",
        "recertifications",
        "manual_edits",
    ];
    let names: Vec<&str> = HISTORY_TABLES.iter().map(|table| table.name).collect();
    assert_eq!(names, expected_names, "the sixteen table names in order");

    let root = scratch("history-query-table-list");
    for table in HISTORY_TABLES {
        let rows = query_history(&root, &format!("SELECT * FROM {}", table.name))
            .unwrap_or_else(|error| panic!("{} reads: {error}", table.name));
        let expected: Vec<String> = table
            .columns
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        assert_eq!(rows.columns, expected, "{} columns", table.name);
    }
}

/// Proves each value kind is copied and a select with no rows gives none.
///
/// Covers: rust-storage/history-query-values
#[test]
fn history_query_values() {
    let rows = query(
        "history-query-values",
        "SELECT id, title, NULL AS n, 7 AS i, 1.5 AS r, x'0102' AS b, CAST(x'ff61' AS TEXT) AS t FROM changes; ",
    )
    .expect("the values select succeeds");
    assert_eq!(
        rows.columns,
        vec!["id", "title", "n", "i", "r", "b", "t"],
        "the seven column names"
    );
    assert_eq!(
        rows.rows,
        vec![vec![
            HistoryValue::Text("001".to_owned()),
            HistoryValue::Text("First".to_owned()),
            HistoryValue::Null,
            HistoryValue::Integer(7),
            HistoryValue::Real(1.5),
            HistoryValue::Blob(vec![1, 2]),
            HistoryValue::Text("\u{fffd}a".to_owned()),
        ]],
        "the one row of seven values"
    );

    let empty = query(
        "history-query-values-empty",
        "SELECT id FROM changes WHERE id = 'x'",
    )
    .expect("the empty select succeeds");
    assert_eq!(empty.columns, vec!["id"], "the column name");
    assert!(empty.rows.is_empty(), "no rows match");
}

/// Proves recursive common table expressions and functions are allowed.
///
/// Covers: rust-storage/history-query-values
#[test]
fn allowed_recursive_and_function_select() {
    let rows = query(
        "history-query-allowed",
        "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 3) SELECT length('ab') AS f, x FROM n ORDER BY x",
    )
    .expect("the recursive select succeeds");
    assert_eq!(rows.columns, vec!["f", "x"], "the columns");
    let expected: Vec<Vec<HistoryValue>> = [1, 2, 3]
        .into_iter()
        .map(|x| vec![HistoryValue::Integer(2), HistoryValue::Integer(x)])
        .collect();
    assert_eq!(rows.rows, expected, "the recursive rows");
}

/// Proves every refused select names its cause and writes no cache folder.
///
/// Covers: rust-storage/refused-history-queries
#[test]
fn refused_history_queries() {
    let cases = [
        (
            "INSERT INTO changes (id) VALUES ('9')",
            "the statement would write to the database",
        ),
        (
            "UPDATE tasks SET done = 1",
            "the statement would write to the database",
        ),
        (
            "DELETE FROM changes",
            "the statement would write to the database",
        ),
        (
            "DROP TABLE changes",
            "the statement would write to the database",
        ),
        (
            "PRAGMA table_info(changes)",
            "the statement would run a pragma",
        ),
        (
            "ATTACH DATABASE 'other.db' AS other",
            "the statement would attach a database",
        ),
        (
            "DETACH DATABASE other",
            "the statement would attach a database",
        ),
        (
            "SELECT name FROM sqlite_master",
            "the statement would read a table osq does not expose (sqlite_master)",
        ),
        (
            "BEGIN",
            "the statement is not a read-only SELECT over the history tables",
        ),
        (
            "SELECT 1; SELECT 2",
            "the input holds a second statement after the first",
        ),
        (
            "SELECT 1;;",
            "the input holds a second statement after the first",
        ),
        (";", "The SQL query contains no statements."),
        ("SELECT nope FROM changes", "no such column: nope"),
    ];
    for (index, (select, cause)) in cases.iter().enumerate() {
        let root = scratch(&format!("history-query-refused-{index}"));
        let result = query_history(&root, select);
        assert_eq!(
            result,
            Err(HistoryQueryError::Refused((*cause).to_owned())),
            "{select}"
        );
        let error = result.expect_err("the select is refused");
        assert_eq!(error.to_string(), *cause, "{select} displays its cause");
        assert!(
            !root.join(".osq").exists(),
            "{select} writes no .osq folder"
        );
    }
}

/// Proves the cache folder and gitignore are created once and left alone.
///
/// Covers: rust-storage/history-query-cache
#[test]
fn history_query_cache() {
    let root = scratch("history-query-cache");
    query_history(&root, "SELECT id FROM changes").expect("the first select succeeds");
    assert!(
        root.join(".osq/read-model.sqlite").is_file(),
        "the first run leaves the read model"
    );
    assert_eq!(
        fs::read_to_string(root.join(".osq/.gitignore")).expect("the gitignore reads"),
        "*\n",
        "the first run writes the gitignore"
    );

    fs::write(root.join(".osq/.gitignore"), "keep\n").expect("write the kept gitignore");
    query_history(&root, "SELECT id FROM changes").expect("the second select succeeds");
    assert!(
        root.join(".osq/read-model.sqlite").is_file(),
        "the second run leaves the read model"
    );
    assert_eq!(
        fs::read_to_string(root.join(".osq/.gitignore")).expect("the gitignore reads"),
        "keep\n",
        "the second run leaves the existing gitignore as it is"
    );
}

/// Proves a row failure and an unwritable cache folder are reported.
///
/// Covers: rust-storage/failed-history-queries
#[test]
fn failed_history_queries() {
    let overflow = query(
        "history-query-failed-overflow",
        "SELECT abs(-9223372036854775808)",
    );
    assert_eq!(
        overflow,
        Err(HistoryQueryError::Failed("integer overflow".to_owned())),
        "the overflowing row fails"
    );
    let error = overflow.expect_err("the overflow fails");
    assert_eq!(error.to_string(), "integer overflow", "the cause displays");

    let root = scratch("history-query-failed-folder");
    fs::write(root.join(".osq"), "not a folder").expect("write the .osq file");
    let result = query_history(&root, "SELECT id FROM changes");
    assert!(
        matches!(result, Err(HistoryQueryError::Failed(_))),
        "the .osq file fails: {result:?}"
    );
}
