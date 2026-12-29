//! Building the SQLite read model from change snapshots.
//!
//! The database is a cache: [`write_read_model`] replaces any file already at
//! its path, and every row derives from the files it reads (ADR 025). Archived
//! snapshots get rows in the given order, a rejected snapshot only adds
//! `notices` rows, and the `label` columns are filled last from
//! `openspec/trials/*.json`.
//!
//! Implements: rust-storage/read-model-tables
//! Implements: rust-storage/read-model-rebuild
//! Implements: rust-storage/read-model-updates
//! Implements: rust-storage/event-table-columns
//! Implements: rust-storage/file-table-columns
//! Implements: rust-storage/spec-table-columns
//! Implements: rust-storage/trial-labels

mod error;
mod event_rows;
mod file_rows;
mod insert_events;
mod insert_files;
mod insert_specs;
mod labels;
mod notice_rows;
mod previous;
mod replace;
mod requirement_rows;
mod rows;
mod stamps;
mod stream_rows;
mod task_outcome_rows;
mod validator_rows;

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use osq_kernel_specs::CapabilityOwnership;
use rusqlite::{Transaction, params};

use crate::read::{
    ChangeEntry, ChangeSnapshot, Location, ManualEdit, list_changes, read_change, read_manual_edits,
};
use file_rows::disclosure_rows;
use insert_events::{insert_events, insert_notices};
use insert_files::{insert_disclosures, insert_manual_edits};
use insert_specs::{insert_requirements, insert_task_outcomes};
use labels::apply_labels;
use previous::{PreviousModel, write_state};
use requirement_rows::requirement_rows;
use rows::{ChangeRow, DeadRow, TaskRow, change_row, dead_rows, task_rows};
use stamps::{change_stamp, duplicated_folders, model_basis};

pub use error::ReadModelError;
pub use insert_specs::write_task_outcomes;
pub use labels::{TrialLabels, read_trial_labels};
pub use replace::replace_read_model;
pub use task_outcome_rows::{TaskOutcome, task_outcomes};

/// Writes the read model database for the given snapshots.
///
/// The database is rebuilt in a file beside `db_path` and renamed over it, so
/// a failed write leaves any previous database whole. Archived snapshots get
/// rows in the given order and the `notices` table gets the archived and
/// rejected snapshots by folder name.
///
/// # Errors
///
/// Returns the errors [`replace_read_model`] raises.
///
/// Implements: rust-storage/read-model-tables
/// Implements: rust-storage/read-model-rebuild
/// Implements: rust-storage/file-table-columns
/// Implements: rust-storage/spec-table-columns
pub fn write_read_model(
    db_path: &Path,
    snapshots: &[ChangeSnapshot],
) -> Result<(), ReadModelError> {
    replace_read_model(db_path, |transaction| {
        for snapshot in snapshots {
            if snapshot.location == Location::Archived {
                insert_snapshot(transaction, snapshot)?;
            }
        }
        insert_notices(transaction, snapshots)?;
        Ok(())
    })
}

/// Reads a project's archived and rejected changes into the read model.
///
/// The trial labels, the manual edits and the ownership are read before the
/// database is touched, so a malformed label file leaves any existing database
/// as it was. A change whose files are unchanged since the previous build keeps
/// its rows from that database; the others are read (ADR 022). Every changed
/// row is then written into one new database in one transaction and renamed
/// over `db_path`. When every change is kept and the shared facts agree, the
/// database file is not written.
///
/// A build holds an exclusive lock on `db_path` with `.lock` appended for its
/// whole run.
///
/// # Errors
///
/// Returns [`ReadModelError::Labels`] when a label file is malformed,
/// [`ReadModelError::Storage`] when a change cannot be read,
/// [`ReadModelError::Io`] when the lock or osq program cannot be read, and the
/// errors [`replace_read_model`] raises.
///
/// Implements: rust-storage/read-model-tables
/// Implements: rust-storage/read-model-updates
/// Implements: rust-storage/file-table-columns
/// Implements: rust-storage/trial-labels
/// Implements: rust-storage/spec-table-columns
pub fn build_read_model(project_root: &Path, db_path: &Path) -> Result<(), ReadModelError> {
    let _lock = lock_database(db_path)?;
    let labels = read_trial_labels(project_root)?;
    let edits = read_manual_edits(project_root);
    let ownerships =
        osq_kernel_specs::read_capability_ownership(&project_root.join("openspec").join("specs"));
    let basis = model_basis(&labels, &edits, &ownerships)?;
    let entries = history_entries(project_root);
    let stamps = current_stamps(&entries);
    let duplicated = duplicated_folders(&entries);
    let previous = PreviousModel::load(db_path).filter(|model| model.basis() == basis);
    let keep = keep_flags(&entries, &stamps, previous.as_ref(), &duplicated);
    if unchanged(previous.as_ref(), entries.len(), &keep) {
        return Ok(());
    }
    let updates = read_updates(&entries, &keep)?;
    replace_read_model(db_path, |transaction| {
        fill_read_model(
            transaction,
            &updates,
            previous.as_ref(),
            &labels,
            &edits,
            &ownerships,
        )?;
        write_state(transaction, &basis, &entries, &stamps)?;
        Ok(())
    })
}

/// One change's update: fresh rows when read, or kept rows when unchanged.
struct Update {
    /// The change's folder entry.
    entry: ChangeEntry,
    /// The freshly read snapshot, or `None` when the previous rows are kept.
    snapshot: Option<ChangeSnapshot>,
}

/// Locks `db_path` with `.lock` appended and holds the lock until dropped.
fn lock_database(db_path: &Path) -> Result<File, ReadModelError> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path(db_path))?;
    file.lock()?;
    Ok(file)
}

/// The lock path for one database: `db_path` with `.lock` appended.
fn lock_path(db_path: &Path) -> PathBuf {
    let mut path = db_path.as_os_str().to_os_string();
    path.push(".lock");
    PathBuf::from(path)
}

/// The archived and rejected changes of a project, in listing order.
fn history_entries(project_root: &Path) -> Vec<ChangeEntry> {
    list_changes(project_root)
        .into_iter()
        .filter(|entry| entry.location != Location::Active)
        .collect()
}

/// The current stamps of every change, taken before any change is read.
fn current_stamps(entries: &[ChangeEntry]) -> Vec<Option<String>> {
    let now = SystemTime::now();
    entries
        .iter()
        .map(|entry| change_stamp(entry, now))
        .collect()
}

/// Whether each change keeps its previous rows.
fn keep_flags(
    entries: &[ChangeEntry],
    stamps: &[Option<String>],
    previous: Option<&PreviousModel>,
    duplicated: &std::collections::BTreeSet<String>,
) -> Vec<bool> {
    entries
        .iter()
        .zip(stamps)
        .map(|(entry, stamp)| {
            previous.is_some_and(|model| {
                model.keeps(
                    &entry.folder,
                    entry.location,
                    stamp.as_deref(),
                    duplicated.contains(&entry.folder),
                )
            })
        })
        .collect()
}

/// Whether every change is kept and no previous change disappeared.
fn unchanged(previous: Option<&PreviousModel>, count: usize, keep: &[bool]) -> bool {
    previous.is_some_and(|model| model.change_count() == count) && keep.iter().all(|kept| *kept)
}

/// Reads the snapshot of every change whose rows are not kept.
fn read_updates(entries: &[ChangeEntry], keep: &[bool]) -> Result<Vec<Update>, ReadModelError> {
    let mut updates = Vec::with_capacity(entries.len());
    for (entry, kept) in entries.iter().zip(keep) {
        let snapshot = if *kept {
            None
        } else {
            Some(read_change(entry)?)
        };
        updates.push(Update {
            entry: entry.clone(),
            snapshot,
        });
    }
    Ok(updates)
}

/// Fills every history table in the rebuild transaction.
fn fill_read_model(
    transaction: &Transaction<'_>,
    updates: &[Update],
    previous: Option<&PreviousModel>,
    labels: &TrialLabels,
    edits: &[ManualEdit],
    ownerships: &[CapabilityOwnership],
) -> Result<(), ReadModelError> {
    for update in updates {
        fill_one_change(transaction, update, previous, ownerships)?;
    }
    fill_notices(transaction, updates, previous)?;
    apply_labels(transaction, labels)?;
    insert_manual_edits(transaction, edits)?;
    Ok(())
}

/// Writes one change's non-notice rows, either read or copied from the old model.
fn fill_one_change(
    transaction: &Transaction<'_>,
    update: &Update,
    previous: Option<&PreviousModel>,
    ownerships: &[CapabilityOwnership],
) -> Result<(), ReadModelError> {
    if let Some(snapshot) = &update.snapshot {
        if snapshot.location == Location::Archived {
            insert_snapshot(transaction, snapshot)?;
            insert_task_outcomes(transaction, std::slice::from_ref(snapshot), ownerships)?;
        }
    } else if update.entry.location == Location::Archived
        && let Some(previous) = previous
    {
        previous.copy_history(transaction, &update.entry.folder)?;
    }
    Ok(())
}

/// Writes the `notices` table by folder name over archived and rejected changes.
fn fill_notices(
    transaction: &Transaction<'_>,
    updates: &[Update],
    previous: Option<&PreviousModel>,
) -> Result<(), ReadModelError> {
    let mut ordered: Vec<&Update> = updates.iter().collect();
    ordered.sort_by(|left, right| left.entry.folder.cmp(&right.entry.folder));
    for update in ordered {
        if let Some(snapshot) = &update.snapshot {
            insert_notices(transaction, std::slice::from_ref(snapshot))?;
        } else if let Some(previous) = previous {
            previous.copy_notices(transaction, &update.entry.folder)?;
        }
    }
    Ok(())
}

/// Inserts one archived snapshot's rows into every table.
fn insert_snapshot(
    transaction: &Transaction<'_>,
    snapshot: &ChangeSnapshot,
) -> Result<(), rusqlite::Error> {
    insert_change(transaction, &change_row(snapshot))?;
    for row in task_rows(snapshot) {
        insert_task(transaction, &row)?;
    }
    for row in dead_rows(snapshot) {
        insert_dead(transaction, &row)?;
    }
    insert_requirements(transaction, &requirement_rows(snapshot))?;
    insert_events(transaction, snapshot)?;
    insert_disclosures(transaction, &disclosure_rows(snapshot))
}

/// Inserts one `changes` row.
fn insert_change(transaction: &Transaction<'_>, row: &ChangeRow) -> Result<(), rusqlite::Error> {
    transaction
        .execute(
            "INSERT INTO changes VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                row.id,
                row.folder,
                row.title,
                row.archived_on,
                row.goal,
                row.tasks,
                row.attempts,
                row.halts,
                row.elapsed_seconds,
                row.cost,
                row.planner,
            ],
        )
        .map(|_| ())
}

/// Inserts one `tasks` row.
fn insert_task(transaction: &Transaction<'_>, row: &TaskRow) -> Result<(), rusqlite::Error> {
    transaction
        .execute(
            "INSERT INTO tasks VALUES (?, ?, ?, ?, ?)",
            params![row.change, row.task, row.title, row.attempts, row.done],
        )
        .map(|_| ())
}

/// Inserts one `dead_attempts` row.
fn insert_dead(transaction: &Transaction<'_>, row: &DeadRow) -> Result<(), rusqlite::Error> {
    transaction
        .execute(
            "INSERT INTO dead_attempts VALUES (?, ?, ?)",
            params![row.change, row.task, row.reason],
        )
        .map(|_| ())
}
