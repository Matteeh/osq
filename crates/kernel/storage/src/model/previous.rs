//! Reading and writing the rows a build keeps from the previous database.
//!
//! The previous database is only a source of rows. Every build still writes a
//! new database and copies kept rows into it (ADR 022), so an open reader of
//! the old file never sees a half-written model.

use std::collections::BTreeMap;
use std::path::Path;

use crate::query::tables::HISTORY_TABLES;
use crate::read::{ChangeEntry, Location};
use rusqlite::types::Value;
use rusqlite::{Connection, OpenFlags, Transaction, params, params_from_iter};

use super::stamps::location_name;

/// The basis digest and change stamps read from an existing model database.
pub(super) struct PreviousModel {
    /// The digest of what every row shared at that build.
    basis: String,
    /// The stamps of archived and rejected changes, keyed by folder and location.
    stamps: BTreeMap<(String, String), Option<String>>,
    /// The read-only connection kept open to copy kept rows.
    connection: Connection,
}

impl PreviousModel {
    /// Opens the database at `db_path`, or gives `None` when it cannot be a model.
    pub(super) fn load(db_path: &Path) -> Option<Self> {
        let connection =
            Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
        if !history_schema_ok(&connection) {
            return None;
        }
        let basis = read_basis(&connection)?;
        let stamps = read_stamps(&connection)?;
        Some(Self {
            basis,
            stamps,
            connection,
        })
    }

    /// The digest of what every row in this database shared.
    pub(super) fn basis(&self) -> &str {
        &self.basis
    }

    /// How many change stamps the database records.
    pub(super) fn change_count(&self) -> usize {
        self.stamps.len()
    }

    /// Whether one change's rows can be kept from this database.
    pub(super) fn keeps(
        &self,
        folder: &str,
        location: Location,
        stamp: Option<&str>,
        duplicated_now: bool,
    ) -> bool {
        let Some(stamp) = stamp else {
            return false;
        };
        if duplicated_now || self.has_duplicate(folder) {
            return false;
        }
        self.stamp(folder, location) == Some(stamp)
    }

    /// The stored stamp of one change, or `None` without a usable one.
    fn stamp(&self, folder: &str, location: Location) -> Option<&str> {
        let key = (folder.to_owned(), location_name(location).to_owned());
        self.stamps.get(&key).and_then(Option::as_deref)
    }

    /// Whether both an archived and a rejected stamp exist for `folder`.
    fn has_duplicate(&self, folder: &str) -> bool {
        let archived = (folder.to_owned(), String::from("archived"));
        let rejected = (folder.to_owned(), String::from("rejected"));
        self.stamps.contains_key(&archived) && self.stamps.contains_key(&rejected)
    }

    /// Copies every non-notice, non-manual history row of one archived change.
    pub(super) fn copy_history(
        &self,
        transaction: &Transaction<'_>,
        folder: &str,
    ) -> Result<(), rusqlite::Error> {
        for table in HISTORY_TABLES {
            if table.name == "notices" || table.name == "manual_edits" {
                continue;
            }
            let key = if table.name == "changes" {
                "folder"
            } else {
                "change"
            };
            copy_table(&self.connection, transaction, table, key, folder)?;
        }
        Ok(())
    }

    /// Copies the `notices` rows of one archived or rejected change.
    pub(super) fn copy_notices(
        &self,
        transaction: &Transaction<'_>,
        folder: &str,
    ) -> Result<(), rusqlite::Error> {
        for table in HISTORY_TABLES
            .iter()
            .filter(|table| table.name == "notices")
        {
            copy_table(&self.connection, transaction, table, "change", folder)?;
        }
        Ok(())
    }
}

/// Reads the one basis digest, refusing a missing or repeated row.
fn read_basis(connection: &Connection) -> Option<String> {
    let mut statement = connection.prepare("SELECT basis FROM model_basis").ok()?;
    let mut rows = statement.query([]).ok()?;
    let basis: String = rows.next().ok()??.get(0).ok()?;
    if rows.next().ok()?.is_some() {
        return None;
    }
    Some(basis)
}

/// Reads every change stamp, refusing repeated change keys.
fn read_stamps(connection: &Connection) -> Option<BTreeMap<(String, String), Option<String>>> {
    let mut statement = connection
        .prepare("SELECT folder, location, stamp FROM model_changes")
        .ok()?;
    let mut rows = statement.query([]).ok()?;
    let mut stamps = BTreeMap::new();
    while let Some(row) = rows.next().ok()? {
        let folder: String = row.get(0).ok()?;
        let location: String = row.get(1).ok()?;
        let stamp: Option<String> = row.get(2).ok()?;
        if stamps.insert((folder, location), stamp).is_some() {
            return None;
        }
    }
    Some(stamps)
}

/// Whether every history table and its columns can be read from `connection`.
fn history_schema_ok(connection: &Connection) -> bool {
    HISTORY_TABLES.iter().all(|table| {
        let sql = format!(
            "SELECT {} FROM {} LIMIT 0",
            table.columns.join(", "),
            table.name
        );
        connection.prepare(&sql).is_ok()
    })
}

/// Copies one table's rows for one change from the old database into the new one.
fn copy_table(
    source: &Connection,
    transaction: &Transaction<'_>,
    table: &crate::query::tables::HistoryTable,
    key: &str,
    folder: &str,
) -> Result<(), rusqlite::Error> {
    let columns = table.columns.join(", ");
    let select_sql = format!(
        "SELECT {columns} FROM {} WHERE {key} = ?1 ORDER BY rowid",
        table.name
    );
    let placeholders = vec!["?"; table.columns.len()].join(", ");
    let insert_sql = format!("INSERT INTO {} VALUES ({placeholders})", table.name);
    let mut select = source.prepare(&select_sql)?;
    let mut rows = select.query(params![folder])?;
    let mut insert = transaction.prepare(&insert_sql)?;
    while let Some(row) = rows.next()? {
        let values = (0..table.columns.len())
            .map(|index| row.get::<_, Value>(index))
            .collect::<Result<Vec<_>, _>>()?;
        insert.execute(params_from_iter(values))?;
    }
    Ok(())
}

/// Writes the basis digest and one stamp per change into the new database.
pub(super) fn write_state(
    transaction: &Transaction<'_>,
    basis: &str,
    entries: &[ChangeEntry],
    stamps: &[Option<String>],
) -> Result<(), rusqlite::Error> {
    transaction.execute(
        "INSERT INTO model_basis (basis) VALUES (?1)",
        params![basis],
    )?;
    let mut statement = transaction
        .prepare("INSERT INTO model_changes (folder, location, stamp) VALUES (?1, ?2, ?3)")?;
    for (entry, stamp) in entries.iter().zip(stamps) {
        statement.execute(params![
            entry.folder,
            location_name(entry.location),
            stamp.as_deref()
        ])?;
    }
    Ok(())
}
