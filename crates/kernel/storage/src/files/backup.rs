//! Copies of a project's database, one for each day it changed.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::database::Database;
use super::database_of;
use crate::read::{timestamp_ms, timestamp_text};

/// What the name of every backup ends with, after its day.
const END: &str = ".db";

/// Where the backups of a project's database go, and how many stay.
///
/// Implements: rust-storage/state-backups
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupRule {
    /// The folder for the backups of every project, or none for a folder next
    /// to the database.
    pub folder: Option<PathBuf>,
    /// The number of backups to keep.
    pub keep: usize,
}

/// Gives the folder that holds the backups of the project at `root` under
/// `rule`, when a database keeps its state.
///
/// Implements: rust-storage/state-backups
#[must_use]
pub fn backup_folder(root: &Path, rule: &BackupRule) -> Option<PathBuf> {
    let file = database_of(root).ok().flatten()?;
    let own = file.parent()?;
    Some(match &rule.folder {
        Some(folder) => folder.join(own.file_name()?),
        None => own.join("backups"),
    })
}

/// Copies the database of the project at `root` to a backup named after the
/// day of `now`, and then removes the oldest ones over `rule`'s number.
///
/// Gives the new backup, or `None` when there is one of that day, when nothing
/// changed since the newest one, or when files keep the state.
///
/// # Errors
///
/// Returns the first error of a file or of the database. No unfinished backup
/// has the name of one.
///
/// Implements: rust-storage/state-backups
pub fn back_up_state(
    root: &Path,
    rule: &BackupRule,
    now: SystemTime,
) -> io::Result<Option<PathBuf>> {
    let Some(folder) = backup_folder(root, rule) else {
        return Ok(None);
    };
    let backup = folder.join(format!("{}{END}", day_of(now)));
    if backup.exists() {
        return Ok(None);
    }
    let Some(file) = database_of(root)? else {
        return Ok(None);
    };
    let database = Database::open(&file)?;
    fs::create_dir_all(&folder)?;
    if backups(&folder)?
        .last()
        .is_some_and(|newest| database.equals(newest))
    {
        return Ok(None);
    }
    let unfinished = folder.join(format!("unfinished-{}", std::process::id()));
    let copied = database
        .copy_to(&unfinished)
        .and_then(|()| fs::rename(&unfinished, &backup));
    if let Err(error) = copied {
        let _ = fs::remove_file(&unfinished);
        return Err(error);
    }
    let kept = backups(&folder)?;
    for old in kept.iter().rev().skip(rule.keep) {
        fs::remove_file(old)?;
    }
    Ok(Some(backup))
}

/// The day of `time` in UTC, as `YYYY-MM-DD`.
///
/// Implements: rust-storage/state-backups
#[must_use]
pub fn day_of(time: SystemTime) -> String {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let mut day = timestamp_text(i64::try_from(since.as_millis()).unwrap_or(i64::MAX));
    day.truncate("YYYY-MM-DD".len());
    day
}

/// The backups in `folder`, oldest first. Any other file is none.
fn backups(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let day = name.to_str().and_then(|name| name.strip_suffix(END));
        if day.is_some_and(|day| timestamp_ms(&format!("{day}T00:00:00.000Z")).is_some()) {
            found.push(entry.path());
        }
    }
    found.sort();
    Ok(found)
}
