//! The one place where storage reaches the files that hold osq's state.
//!
//! Everything a change's `.run/` folder and `openspec/.run/` hold is read and
//! written with these functions. A project whose `osq.toml` names a database
//! keeps it there (ADR 035); any other project, and any other path, is plain
//! files.

/// Copies of the database.
mod backup;
/// The database that keeps a project's state.
mod database;
/// Telling a path of osq's state from any other.
mod place;

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use osq_kernel_specs::FileMemo;

use crate::write::{append_line, write_durable};
pub use backup::{BackupRule, back_up_state, backup_folder, day_of};
pub(crate) use database::Database;
pub(crate) use place::is_working;
use place::{Place, place_of};

/// The database that holds `path`, and where in it, or `None` for a file.
fn stored(path: &Path) -> io::Result<Option<(Database, Place)>> {
    let Some(place) = place_of(path).filter(|place| !is_working(&place.path)) else {
        return Ok(None);
    };
    let Some(file) = database_of(&place.root)? else {
        return Ok(None);
    };
    let database = Database::open(&file)?;
    if place.path.is_empty() || place.path.split('/').next() == Some(RESULTS) {
        take_in_results(&database, path, &place)?;
    }
    Ok(Some((database, place)))
}

/// The folder under `.run/` that agents write their results to.
const RESULTS: &str = "results";

/// Stores every result an agent wrote since the stored one, because an agent
/// writes files and knows no database.
fn take_in_results(database: &Database, path: &Path, place: &Place) -> io::Result<()> {
    let depth = place
        .path
        .split('/')
        .filter(|name| !name.is_empty())
        .count();
    let run = path.ancestors().nth(depth).unwrap_or(path);
    for name in names_on_disk(&run.join(RESULTS)).unwrap_or_default() {
        let file = run.join(RESULTS).join(&name);
        let written = fs::metadata(&file)?.modified()?;
        let kept = format!("{RESULTS}/{name}");
        let stored = database.version(&place.change, &kept).ok();
        if stored.is_none_or(|(_, stored)| stored < written) {
            database.write(&place.change, &kept, &fs::read(&file)?, written)?;
        }
    }
    Ok(())
}

/// Removes the file an agent wrote for a result that is stored no longer, so
/// that it is not taken in again.
fn forget_result(file: &Path, place: &Place) -> io::Result<()> {
    if place.path.starts_with(RESULTS) && file.exists() {
        fs::remove_file(file)?;
    }
    Ok(())
}

impl Place {
    /// Wakes the watchers of this place's change after a write, and gives
    /// `result`. A watcher's own cursor wakes nobody.
    fn woken<T>(&self, database: &Database, result: io::Result<T>) -> io::Result<T> {
        if result.is_ok() && !self.path.starts_with("delivered/") {
            database.wake(&self.change);
        }
        result
    }
}

/// Gives the folder whose files change with the state of the project at
/// `root`, when a database keeps it. Each file has the name of a change.
///
/// Implements: rust-storage/state-wake-files
#[must_use]
pub fn state_wake_folder(root: &Path) -> Option<PathBuf> {
    let file = database_of(root).ok().flatten()?;
    Some(database::wake_folder(&file))
}

/// Gives whether a database keeps the state of the project whose tree is at
/// `root`, so that git knows nothing of it.
///
/// Implements: rust-storage/state-in-a-database
#[must_use]
pub fn is_state_in_database(root: &Path) -> bool {
    database_of(root).is_ok_and(|file| file.is_some())
}

/// Checks that osq can work on the project at `root`: that its database, when
/// it has one, is there and has tables this osq knows. The first clone that
/// asks owns the state, and any other is refused while the owner is there.
///
/// # Errors
///
/// Returns what is wrong with the database and what to do about it.
///
/// Implements: rust-storage/state-check
/// Implements: rust-storage/state-owner
pub fn check_state(root: &Path) -> io::Result<()> {
    match database_of(root) {
        Ok(Some(file)) => Database::open(&file)?.claim(&setting_root(root)),
        Ok(None) | Err(_) => Ok(()),
    }
}

/// Gives whether a database keeps the state under the `.run/` folder `run`.
pub(crate) fn is_in_database(run: &Path) -> bool {
    stored(run).is_ok_and(|kept| kept.is_some())
}

/// Gives the text of the state at `path` when a database keeps it.
///
/// Implements: rust-storage/state-in-a-database
#[must_use]
pub fn state_in_database(path: &Path) -> Option<Option<String>> {
    stored(path).ok().flatten().map(|_| read(path).ok())
}

/// Gives the folder whose state the path `path` belongs to, such as a change's,
/// or `path` itself when it is no state.
///
/// Implements: rust-storage/state-in-a-database
#[must_use]
pub fn folder_of_state(path: &str) -> &str {
    path.split_once("/.run/").map_or(path, |(folder, _)| folder)
}

/// The database id in each `osq.toml` read, or why it cannot be read.
static IDS: FileMemo<Result<Option<String>, String>> = FileMemo::new();

/// The checkout that each git worktree belongs to, by the worktree's `.git`.
static CHECKOUTS: FileMemo<Option<PathBuf>> = FileMemo::new();

/// The folder whose `osq.toml` says where the state of the tree at `root` is:
/// the checkout when the tree is one of its git worktrees, else the tree.
///
/// A worktree's own `osq.toml` can be older than the setting.
fn setting_root(root: &Path) -> PathBuf {
    let checkout = CHECKOUTS.read(&root.join(".git"), |text| {
        let (checkout, _) = text
            .strip_prefix("gitdir: ")?
            .split_once("/.git/worktrees/")?;
        Some(PathBuf::from(checkout))
    });
    checkout
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf())
}

/// The database file of the project whose tree is at `root`, if it has one.
///
/// An `osq.toml` that names a `[state]` table and does not parse is an error,
/// because reading files in place of the database would show an empty project.
fn database_of(root: &Path) -> io::Result<Option<PathBuf>> {
    let id = match IDS.read(&setting_root(root).join("osq.toml"), database_id) {
        Ok(id) => id.map_err(io::Error::other)?,
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    Ok(id.map(|id| home.join(".osq/projects").join(id).join("osq.db")))
}

/// The `[state] database` id in the text of an `osq.toml`.
fn database_id(text: &str) -> Result<Option<String>, String> {
    match text.parse::<toml::Table>() {
        Ok(table) => Ok(table
            .get("state")
            .and_then(|state| state.get("database")?.as_str())
            .map(str::to_owned)),
        Err(error) if text.contains("[state]") => Err(error.to_string()),
        Err(_) => Ok(None),
    }
}

/// Reads the text at `path`.
pub(crate) fn read(path: &Path) -> io::Result<String> {
    match stored(path)? {
        Some((database, place)) => String::from_utf8(database.read(&place.change, &place.path)?)
            .map_err(|error| io::Error::new(ErrorKind::InvalidData, error)),
        None => fs::read_to_string(path),
    }
}

/// Gives the value `build` makes of the text at `path`, from `memo` while the
/// text stays the same.
pub(crate) fn remembered<T: Clone>(
    memo: &FileMemo<T>,
    path: &Path,
    build: impl FnOnce(&str) -> T,
) -> io::Result<T> {
    match stored(path)? {
        Some(_) => read(path).map(|text| build(&text)),
        None => memo.read(path, build),
    }
}

/// Reads the bytes at `path`.
pub(crate) fn read_bytes(path: &Path) -> io::Result<Vec<u8>> {
    match stored(path)? {
        Some((database, place)) => database.read(&place.change, &place.path),
        None => fs::read(path),
    }
}

/// Reads the bytes at `path` from the byte `offset` on.
pub(crate) fn read_from(path: &Path, offset: u64) -> io::Result<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    if let Some((database, place)) = stored(path)? {
        return database.read_from(&place.change, &place.path, offset);
    }
    let mut file = fs::File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Gives the number of bytes at `path`.
pub(crate) fn size(path: &Path) -> io::Result<u64> {
    match stored(path)? {
        Some((database, place)) => database.size(&place.change, &place.path),
        None => Ok(fs::metadata(path)?.len()),
    }
}

/// Gives a text that changes with every write to the state of `change`, or
/// `None` when its state is files.
pub(crate) fn stamp(change: &Path) -> io::Result<Option<String>> {
    match stored(&change.join(".run"))? {
        Some((database, place)) => database.stamp(&place.change).map(Some),
        None => Ok(None),
    }
}

/// Gives the names directly under `folder` that are text, in byte order.
pub(crate) fn names(folder: &Path) -> io::Result<Vec<String>> {
    let Some((database, place)) = stored(folder)? else {
        return Ok(names_on_disk(folder)?.into_iter().collect());
    };
    let mut names = database.names(&place.change, &place.path)?;
    let working = names_on_disk(folder).unwrap_or_default();
    names.extend(
        working
            .into_iter()
            .filter(|name| is_working(format!("{}/{name}", place.path).trim_start_matches('/'))),
    );
    if names.is_empty() {
        return Err(io::Error::from(ErrorKind::NotFound));
    }
    Ok(names.into_iter().collect())
}

/// Gives every path of state under the `.run/` folder `run`, in byte order.
pub(crate) fn paths(run: &Path) -> io::Result<Vec<String>> {
    match stored(run)? {
        Some((database, place)) => database.paths(&place.change, &place.path),
        None => paths_on_disk(run),
    }
}

/// Gives the path of every file under `folder`, relative to it with `/`, in
/// byte order, and none when the folder is missing.
pub(crate) fn paths_on_disk(folder: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths = Vec::new();
    collect_paths("", entries, &mut paths)?;
    paths.sort();
    Ok(paths)
}

/// Collects the relative paths of the files in `entries` under `prefix`.
fn collect_paths(prefix: &str, entries: fs::ReadDir, paths: &mut Vec<String>) -> io::Result<()> {
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if entry.file_type()?.is_dir() {
            let children = fs::read_dir(entry.path())?;
            collect_paths(&path, children, paths)?;
        } else {
            paths.push(path);
        }
    }
    Ok(())
}

/// The UTF-8 names of the files and folders directly in `folder` on the disk.
fn names_on_disk(folder: &Path) -> io::Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(folder)? {
        names.extend(entry?.file_name().into_string().ok());
    }
    Ok(names)
}

/// Gives whether anything is at `path`, readable or not.
pub(crate) fn exists(path: &Path) -> bool {
    match stored(path) {
        Ok(Some((database, place))) => database
            .exists(&place.change, &place.path)
            .unwrap_or_default(),
        Ok(None) => path.try_exists().unwrap_or(true),
        Err(_) => false,
    }
}

/// Gives whether a file is at `path`.
pub(crate) fn is_file(path: &Path) -> bool {
    match stored(path) {
        Ok(Some((database, place))) => database.version(&place.change, &place.path).is_ok(),
        Ok(None) => path.is_file(),
        Err(_) => false,
    }
}

/// Gives when the file at `path` was last written.
pub(crate) fn modified(path: &Path) -> io::Result<SystemTime> {
    match stored(path)? {
        Some((database, place)) => Ok(database.version(&place.change, &place.path)?.1),
        None => fs::metadata(path)?.modified(),
    }
}

/// Replaces what is at `path` with `bytes`, creating its folder.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some((database, place)) = stored(path)? {
        return place.woken(
            &database,
            database.write(&place.change, &place.path, bytes, SystemTime::now()),
        );
    }
    create_folder_of(path)?;
    write_durable(path, bytes)
}

/// Appends `line` to what is at `path`, creating its folder.
pub(crate) fn append(path: &Path, line: &str) -> io::Result<()> {
    if let Some((database, place)) = stored(path)? {
        return place.woken(&database, database.append(&place.change, &place.path, line));
    }
    create_folder_of(path)?;
    append_line(path, line)
}

/// Writes `bytes` at `path` when nothing is there, creating its folder.
pub(crate) fn create(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    if let Some((database, place)) = stored(path)? {
        return place.woken(
            &database,
            database.create_record(&place.change, &place.path, bytes),
        );
    }
    create_folder_of(path)?;
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?
        .write_all(bytes)
}

/// Moves what is at `from` to `to`, in the same change.
pub(crate) fn rename(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(((database, place), target)) = stored(from)?.zip(place_of(to)) {
        let moved = database.rename(&place.change, &place.path, &target.path);
        return place.woken(&database, moved.and_then(|()| forget_result(from, &place)));
    }
    fs::rename(from, to)
}

/// Removes the file at `path`.
pub(crate) fn remove(path: &Path) -> io::Result<()> {
    match stored(path)? {
        Some((database, place)) => {
            let removed = database.remove(&place.change, &place.path);
            place.woken(
                &database,
                removed.and_then(|()| forget_result(path, &place)),
            )
        }
        None => fs::remove_file(path),
    }
}

/// Removes everything directly under `folder` except the names in `kept`.
pub(crate) fn clear(folder: &Path, kept: &[&str]) -> io::Result<()> {
    if let Some((database, place)) = stored(folder)? {
        database.together(|| {
            for path in database.paths(&place.change, &place.path)? {
                if !kept.contains(&path.as_str()) {
                    database.remove(&place.change, &path)?;
                }
            }
            Ok(())
        })?;
    }
    for name in names_on_disk(folder).unwrap_or_default() {
        let path = folder.join(&name);
        if kept.contains(&name.as_str()) {
            continue;
        }
        if path.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// Runs `steps` on the state of `folder` as one, when a database holds it.
///
/// With files, each step stands on its own, as it always did.
pub(crate) fn together<T>(folder: &Path, steps: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
    match stored(folder)? {
        Some((database, place)) => place.woken(&database, database.together(steps)),
        None => steps(),
    }
}

/// Creates the folder that holds `path`.
fn create_folder_of(path: &Path) -> io::Result<()> {
    path.parent().map_or(Ok(()), fs::create_dir_all)
}
