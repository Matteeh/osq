//! Running one read-only query over the read model.

pub(crate) mod json;
mod text;

use std::env;
use std::path::Path;

use osq_core::{FeatureError, Output};
use osq_kernel_storage::{HistoryQueryError, HistoryRows, query_history};

/// The command every failure names.
const COMMAND: &str = "query";
/// The prefix of every refusal message.
const REFUSED: &str = "osq query refused: ";

/// Runs the report feature's `query` for one select and output mode.
///
/// With no select, or one that is blank, it returns the table list and
/// touches no file. Otherwise it runs the select through storage and prints
/// its rows, as text or JSON.
///
/// # Errors
///
/// Returns [`FeatureError::failed`] for every failure the query requirements
/// name.
///
/// Implements: rust-report/query-output-parity
/// Implements: rust-report/query-table-list
/// Implements: rust-report/query-rows
/// Implements: rust-report/query-json-output
pub(super) fn run_query(
    root: &Path,
    select: Option<&str>,
    json: bool,
) -> Result<Output, FeatureError> {
    match select {
        None => Ok(Output::text(text::table_list())),
        Some(select) if select.trim().is_empty() => Ok(Output::text(text::table_list())),
        Some(select) => query_rows(root, select, json),
    }
}

/// Runs one select through storage and formats the rows it returns.
///
/// Implements: rust-report/query-rows
/// Implements: rust-report/query-errors
/// Implements: rust-report/query-refusals
/// Implements: rust-report/query-denial-causes
/// Implements: rust-report/query-other-denials
/// Implements: rust-report/query-second-statement
/// Implements: rust-report/query-cache
/// Implements: rust-report/query-json-output
fn query_rows(root: &Path, select: &str, json: bool) -> Result<Output, FeatureError> {
    let absolute = std::path::absolute(root).map_err(|error| failed(error.to_string()))?;
    let rows = query_history(&absolute, select).map_err(query_error)?;
    let home = env::var("HOME").unwrap_or_default();
    Ok(Output::text(format_rows(
        &rows,
        &absolute.to_string_lossy(),
        &home,
        json,
    )))
}

/// Maps a storage query error to the report feature's failure message.
///
/// Implements: rust-report/query-errors
/// Implements: rust-report/query-refusals
/// Implements: rust-report/query-denial-causes
/// Implements: rust-report/query-other-denials
/// Implements: rust-report/query-second-statement
fn query_error(error: HistoryQueryError) -> FeatureError {
    match error {
        HistoryQueryError::Refused(cause) => refused(&cause),
        HistoryQueryError::Failed(cause) => failed(cause),
    }
}

/// Formats the columns and rows as text or as one JSON array.
///
/// Implements: rust-report/query-output-parity
/// Implements: rust-report/query-rows
/// Implements: rust-report/query-json-output
fn format_rows(rows: &HistoryRows, root: &str, home: &str, json: bool) -> String {
    let columns = &rows.columns;
    let mut output = if json {
        Vec::new()
    } else {
        vec![columns.join("\t")]
    };
    for row in &rows.rows {
        let cells = row
            .iter()
            .map(|value| {
                if json {
                    json::value_text(value, root, home)
                } else {
                    text::cell_text(value, root, home)
                }
            })
            .collect::<Vec<_>>();
        output.push(if json {
            json::object_text(columns, &cells)
        } else {
            cells.join("\t")
        });
    }
    if json {
        format!("[{}]", output.join(","))
    } else {
        output.join("\n")
    }
}

/// A refusal: the cause, a newline and the table list.
///
/// Implements: rust-report/query-errors
fn refused(cause: &str) -> FeatureError {
    failed(format!("{REFUSED}{cause}\n{}", text::table_list()))
}

/// A `query` failure with one message.
///
/// Implements: rust-report/query-errors
fn failed(message: impl Into<String>) -> FeatureError {
    FeatureError::failed(COMMAND, message)
}
