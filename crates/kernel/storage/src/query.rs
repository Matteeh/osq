//! Running one read-only select over a project's history.

mod authorize;
pub mod tables;

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::types::ValueRef;
use rusqlite::{Connection, Statement};

use crate::model::build_read_model;

/// The cache folder below the project root.
const CACHE_DIR: &str = ".osq";
/// The gitignore file the cache folder holds.
const GITIGNORE_FILE: &str = ".gitignore";
/// The gitignore's contents, as TypeScript's stream index writes it.
const GITIGNORE_CONTENT: &str = "*\n";
/// The read model's file name inside the cache folder.
const READ_MODEL_FILE: &str = "read-model.sqlite";
/// The message for an argument that holds no SQL statement.
const NO_STATEMENT: &str = "The SQL query contains no statements.";

/// Why a history query was refused or failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryQueryError {
    /// The select is not one read-only query over the history tables.
    Refused(String),
    /// A folder, database or row could not be read or written.
    Failed(String),
}

impl fmt::Display for HistoryQueryError {
    /// Writes the cause alone.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(cause) | Self::Failed(cause) => formatter.write_str(cause),
        }
    }
}

impl std::error::Error for HistoryQueryError {}

/// One cell of a history query result, copied out of SQLite.
#[derive(Clone, Debug, PartialEq)]
pub enum HistoryValue {
    /// SQL null.
    Null,
    /// A 64-bit signed integer.
    Integer(i64),
    /// A 64-bit floating-point number.
    Real(f64),
    /// Text, with invalid UTF-8 bytes replaced.
    Text(String),
    /// A byte string.
    Blob(Vec<u8>),
}

/// The columns and rows one history query returned.
#[derive(Clone, Debug, PartialEq)]
pub struct HistoryRows {
    /// The column names as the select names them.
    pub columns: Vec<String>,
    /// The rows, each with one value per column.
    pub rows: Vec<Vec<HistoryValue>>,
}

/// Runs one read-only select over the project's history read model.
///
/// The select is checked before any file is written, then the cache folder and
/// its gitignore are created when missing, the read model is rebuilt at
/// `<root>/.osq/read-model.sqlite`, and the select runs on it.
///
/// # Errors
///
/// Returns [`HistoryQueryError::Refused`] when the select is not a single
/// read-only select over the history tables, and
/// [`HistoryQueryError::Failed`] when the cache folder, read model or a row
/// cannot be read or written.
///
/// Implements: rust-storage/history-query
/// Implements: rust-storage/history-query-refusals
pub fn query_history(root: &Path, select: &str) -> Result<HistoryRows, HistoryQueryError> {
    validate(select)?;
    let db_path = prepare_directory(root)?;
    build_read_model(root, &db_path)
        .map_err(|error| HistoryQueryError::Failed(error.to_string()))?;
    let connection = Connection::open(&db_path).map_err(|error| sqlite_failure(&error))?;
    let mut statement = authorize::prepare(&connection, select)?
        .ok_or_else(|| HistoryQueryError::Refused(NO_STATEMENT.to_owned()))?;
    read_rows(&mut statement)
}

/// Checks the select against an in-memory schema of the history tables.
///
/// Implements: rust-storage/history-query-refusals
fn validate(select: &str) -> Result<(), HistoryQueryError> {
    let validation = authorize::schema_database()?;
    if authorize::prepare(&validation, select)?.is_none() {
        return Err(HistoryQueryError::Refused(NO_STATEMENT.to_owned()));
    }
    Ok(())
}

/// Creates the cache folder and its gitignore, then returns the database path.
///
/// Implements: rust-storage/history-query
fn prepare_directory(root: &Path) -> Result<PathBuf, HistoryQueryError> {
    let cache = root.join(CACHE_DIR);
    fs::create_dir_all(&cache).map_err(|error| failed(error.to_string()))?;
    let gitignore = cache.join(GITIGNORE_FILE);
    if !gitignore.exists() {
        fs::write(&gitignore, GITIGNORE_CONTENT).map_err(|error| failed(error.to_string()))?;
    }
    Ok(cache.join(READ_MODEL_FILE))
}

/// Copies the prepared statement's columns and rows out of SQLite.
///
/// Implements: rust-storage/history-query
fn read_rows(statement: &mut Statement<'_>) -> Result<HistoryRows, HistoryQueryError> {
    let columns = statement
        .column_names()
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<Vec<_>>();
    let mut rows_out = Vec::new();
    let mut rows = statement
        .query([])
        .map_err(|error| sqlite_failure(&error))?;
    while let Some(row) = rows.next().map_err(|error| sqlite_failure(&error))? {
        let mut cells = Vec::with_capacity(columns.len());
        for index in 0..columns.len() {
            let value = row.get_ref(index).map_err(|error| sqlite_failure(&error))?;
            cells.push(history_value(value));
        }
        rows_out.push(cells);
    }
    Ok(HistoryRows {
        columns,
        rows: rows_out,
    })
}

/// Copies one SQLite value into a plain history value.
///
/// Implements: rust-storage/history-query
fn history_value(value: ValueRef<'_>) -> HistoryValue {
    match value {
        ValueRef::Null => HistoryValue::Null,
        ValueRef::Integer(number) => HistoryValue::Integer(number),
        ValueRef::Real(number) => HistoryValue::Real(number),
        ValueRef::Text(bytes) => HistoryValue::Text(String::from_utf8_lossy(bytes).into_owned()),
        ValueRef::Blob(bytes) => HistoryValue::Blob(bytes.to_vec()),
    }
}

/// A failure with one cause.
///
/// Implements: rust-storage/history-query
fn failed(message: String) -> HistoryQueryError {
    HistoryQueryError::Failed(message)
}

/// A SQLite failure wrapped with SQLite's own message.
///
/// Implements: rust-storage/history-query
fn sqlite_failure(error: &rusqlite::Error) -> HistoryQueryError {
    failed(sqlite_message(error))
}

/// SQLite's own message for an error.
///
/// Implements: rust-storage/history-query
fn sqlite_message(error: &rusqlite::Error) -> String {
    match error {
        rusqlite::Error::SqlInputError { msg, .. } => msg.clone(),
        rusqlite::Error::SqliteFailure(_, Some(message)) => message.clone(),
        rusqlite::Error::SqliteFailure(inner, None) => inner.to_string(),
        other => other.to_string(),
    }
}
