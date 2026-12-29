//! The table list and the cell text of one query result.

use osq_kernel_storage::{HISTORY_TABLES, HistoryValue};

/// The table list: one `name(column, column, ...)` line per table.
///
/// Implements: rust-report/query-table-list
pub(super) fn table_list() -> String {
    HISTORY_TABLES
        .iter()
        .map(|table| format!("{}({})", table.name, table.columns.join(", ")))
        .collect::<Vec<_>>()
        .join("\n")
}

/// One cell's text: empty for null, rewritten text for text, digits otherwise.
///
/// Implements: rust-report/query-cells
pub(super) fn cell_text(value: &HistoryValue, root: &str, home: &str) -> String {
    match value {
        HistoryValue::Null => String::new(),
        HistoryValue::Integer(number) => number.to_string(),
        HistoryValue::Real(number) => number.to_string(),
        HistoryValue::Blob(bytes) => bytes
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(","),
        HistoryValue::Text(text) => rewrite_paths(text, root, home).replace('\n', "\\n"),
    }
}

/// Replaces the root with `.`, then a non-empty home with `~`.
///
/// Implements: rust-report/query-cells
/// Implements: rust-report/query-json-values
pub(super) fn rewrite_paths(text: &str, root: &str, home: &str) -> String {
    let rewritten = text.replace(root, ".");
    if home.is_empty() {
        rewritten
    } else {
        rewritten.replace(home, "~")
    }
}
