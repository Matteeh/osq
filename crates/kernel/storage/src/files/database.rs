//! The database that keeps a project's state in place of files (ADR 035).

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior, params,
};

/// The version of the tables this program reads and writes.
const VERSION: i64 = 1;

/// The tables of a new database.
///
/// `events` holds one row per line of an event stream, with the byte its line
/// starts at, so a reader's place in a stream means the same as in a file.
/// `records` holds one row per path, streams included, whose text is in
/// `events`. A write gives the row a new `id`, which is never used again.
/// `owner` holds at most one row, the folder of the clone that owns the state.
const TABLES: &str = "
CREATE TABLE events (
  change TEXT NOT NULL, stream TEXT NOT NULL, number INTEGER NOT NULL,
  start INTEGER NOT NULL, line BLOB NOT NULL,
  PRIMARY KEY (change, stream, number)
) STRICT, WITHOUT ROWID;
CREATE TABLE records (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  change TEXT NOT NULL, path TEXT NOT NULL, written INTEGER NOT NULL, text BLOB,
  UNIQUE (change, path)
) STRICT;
CREATE TABLE owner (clone TEXT NOT NULL) STRICT;
";

/// How long a write waits for another process.
const WAIT: Duration = Duration::from_secs(30);

thread_local! {
    /// The databases this thread has open, by path.
    static OPEN: RefCell<HashMap<PathBuf, Rc<Connection>>> = RefCell::new(HashMap::new());
}

/// An open database of one project's state.
#[derive(Clone)]
pub(crate) struct Database {
    /// This thread's connection.
    connection: Rc<Connection>,
    /// The database file.
    file: PathBuf,
}

/// The folder next to the database `file` where each write to a change
/// touches the file with the change's name, so that a watcher wakes.
pub(super) fn wake_folder(file: &Path) -> PathBuf {
    file.with_file_name("changed")
}

/// Turns a database error into the error the callers of files expect.
#[expect(
    clippy::needless_pass_by_value,
    reason = "it is used as a function of map_err"
)]
fn failed(error: rusqlite::Error) -> io::Error {
    io::Error::other(error.to_string())
}

/// A text that every write to a database changes.
fn contents(connection: &Connection) -> rusqlite::Result<String> {
    connection.query_row(
        "SELECT count(*) || ' ' || coalesce(max(id), 0) || ' ' || coalesce(sum(id), 0)
         FROM records",
        [],
        |row| row.get(0),
    )
}

/// The error of a record that is not there.
fn missing() -> io::Error {
    io::Error::from(ErrorKind::NotFound)
}

/// A time as nanoseconds since the Unix epoch, below zero before it.
fn nanoseconds(time: SystemTime) -> i64 {
    let number = |length: Duration| i64::try_from(length.as_nanos()).unwrap_or(i64::MAX);
    match time.duration_since(UNIX_EPOCH) {
        Ok(since) => number(since),
        Err(error) => -number(error.duration()),
    }
}

/// Gives whether `path` is a stream, which grows line by line.
fn is_stream(path: &str) -> bool {
    path.strip_suffix(".jsonl").is_some()
}

impl Database {
    /// Opens the database at `file`, which has to exist.
    pub(crate) fn open(file: &Path) -> io::Result<Self> {
        if let Some(connection) = OPEN.with_borrow(|open| open.get(file).cloned()) {
            return Ok(Self {
                connection,
                file: file.to_path_buf(),
            });
        }
        if !file.exists() {
            return Err(io::Error::new(
                ErrorKind::NotFound,
                format!(
                    "this project's database is missing: {}\nBackups are in {}, or in the state.backupDir of osq.toml. To go back to one, stop osq, remove osq.db-wal and osq.db-shm, and copy the backup to osq.db.",
                    file.display(),
                    file.with_file_name("backups").display()
                ),
            ));
        }
        let connection =
            Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(failed)?;
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(failed)?;
        if version != VERSION {
            return Err(io::Error::other(format!(
                "{} has tables of version {version}, and this osq reads version {VERSION}.\nUse the osq that wrote it.",
                file.display()
            )));
        }
        connection.busy_timeout(WAIT).map_err(failed)?;
        // A backup that was put back has the other mode.
        connection
            .query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))
            .map_err(failed)?;
        let connection = Rc::new(connection);
        OPEN.with_borrow_mut(|open| open.insert(file.to_path_buf(), connection.clone()));
        Ok(Self {
            connection,
            file: file.to_path_buf(),
        })
    }

    /// Makes the folder `clone` the owner, unless another one that is still
    /// there is it. Two clones would hand out the same change numbers and run
    /// the same tasks.
    pub(super) fn claim(&self, clone: &Path) -> io::Result<()> {
        let clone = fs::canonicalize(clone)?;
        let clone = clone.to_string_lossy();
        if self.owner()?.as_deref() == Some(&*clone) {
            return Ok(());
        }
        self.together(|| {
            if let Some(owner) = self.owner()?
                && Path::new(&owner).exists()
            {
                return Err(io::Error::other(format!(
                    "this project's state belongs to another clone on this machine: {owner}\nRun osq there. Once that folder is gone, this clone takes over."
                )));
            }
            self.connection
                .execute("DELETE FROM owner", [])
                .and_then(|_| {
                    self.connection
                        .execute("INSERT INTO owner VALUES (?)", [&*clone])
                })
                .map_err(failed)
                .map(|_| ())
        })
    }

    /// The folder of the clone that owns the state, once there is one.
    fn owner(&self) -> io::Result<Option<String>> {
        self.connection
            .query_row("SELECT clone FROM owner", [], |row| row.get(0))
            .optional()
            .map_err(failed)
    }

    /// Creates a new database at `file`, which must not exist.
    pub(crate) fn create(file: &Path) -> io::Result<Self> {
        fs::create_dir_all(wake_folder(file))?;
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(file)?;
        let connection = Connection::open(file).map_err(failed)?;
        connection
            .execute_batch(&format!(
                "BEGIN; {TABLES} PRAGMA user_version = {VERSION}; COMMIT;"
            ))
            .map_err(failed)?;
        drop(connection);
        Self::open(file)
    }

    /// Closes this new database and removes its files.
    pub(crate) fn discard(self) {
        OPEN.with_borrow_mut(|open| open.remove(&self.file));
        drop(self.connection);
        let _ = fs::remove_file(&self.file);
        let _ = fs::remove_dir_all(wake_folder(&self.file));
    }

    /// Writes a copy of the whole database to the new file `to`, while other
    /// programs may go on writing to the database.
    pub(super) fn copy_to(&self, to: &Path) -> io::Result<()> {
        self.connection
            .execute("VACUUM INTO ?", [to.to_string_lossy()])
            .map_err(failed)
            .map(|_| ())
    }

    /// Whether the copy at `file` holds everything that is stored now.
    pub(super) fn equals(&self, file: &Path) -> bool {
        Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .and_then(|copy| Ok(contents(&copy)? == contents(&self.connection)?))
            .unwrap_or(false)
    }

    /// Runs `steps` as one: all of what they write is kept, or none of it.
    pub(crate) fn together<T>(&self, steps: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        if !self.connection.is_autocommit() {
            return steps();
        }
        let transaction =
            Transaction::new_unchecked(&self.connection, TransactionBehavior::Immediate)
                .map_err(failed)?;
        let result = steps()?;
        transaction.commit().map_err(failed)?;
        Ok(result)
    }

    /// Wakes whoever watches `change`, unless more writes belong to this one.
    ///
    /// A lost wake-up costs time and nothing else, because watchers also look
    /// now and then.
    pub(crate) fn wake(&self, change: &str) {
        if self.connection.is_autocommit() {
            let name = if change.is_empty() { "project" } else { change };
            let _ = fs::write(wake_folder(&self.file).join(name), b"changed");
        }
    }

    /// The bytes at `path` of `change`.
    pub(crate) fn read(&self, change: &str, path: &str) -> io::Result<Vec<u8>> {
        if is_stream(path) {
            return self.read_from(change, path, 0);
        }
        self.connection
            .prepare_cached("SELECT text FROM records WHERE change = ? AND path = ?")
            .and_then(|mut query| query.query_row([change, path], |row| row.get(0)).optional())
            .map_err(failed)?
            .ok_or_else(missing)
    }

    /// The bytes of a stream from the byte `offset` on.
    pub(crate) fn read_from(&self, change: &str, path: &str, offset: u64) -> io::Result<Vec<u8>> {
        if !self.exists(change, path)? {
            return Err(missing());
        }
        let offset = i64::try_from(offset).unwrap_or(i64::MAX);
        let mut query = self
            .connection
            .prepare_cached(
                "SELECT start, line FROM events WHERE change = ?1 AND stream = ?2 AND number >=
                 (SELECT coalesce(max(number), 0) FROM events
                  WHERE change = ?1 AND stream = ?2 AND start <= ?3)
                 ORDER BY number",
            )
            .map_err(failed)?;
        let mut rows = query.query(params![change, path, offset]).map_err(failed)?;
        let mut bytes = Vec::new();
        while let Some(row) = rows.next().map_err(failed)? {
            let start: i64 = row.get(0).map_err(failed)?;
            let line: Vec<u8> = row.get(1).map_err(failed)?;
            let passed = usize::try_from(offset - start).unwrap_or(0);
            bytes.extend_from_slice(line.get(passed..).unwrap_or_default());
        }
        Ok(bytes)
    }

    /// The number of bytes of the stream at `path`.
    pub(crate) fn size(&self, change: &str, path: &str) -> io::Result<u64> {
        let size: Option<i64> = self
            .connection
            .prepare_cached(
                "SELECT (SELECT start + length(line) FROM events WHERE change = ?1
                 AND stream = ?2 ORDER BY number DESC LIMIT 1) FROM records
                 WHERE change = ?1 AND path = ?2",
            )
            .and_then(|mut query| query.query_row([change, path], |row| row.get(0)).optional())
            .map_err(failed)?
            .ok_or_else(missing)?;
        Ok(size.and_then(|size| u64::try_from(size).ok()).unwrap_or(0))
    }

    /// A text that every write to `change` changes.
    pub(crate) fn stamp(&self, change: &str) -> io::Result<String> {
        self.connection
            .prepare_cached(
                "SELECT count(*) || ' ' || coalesce(max(id), 0) || ' ' || coalesce(sum(id), 0)
                 FROM records WHERE change = ?",
            )
            .and_then(|mut query| query.query_row([change], |row| row.get(0)))
            .map_err(failed)
    }

    /// The number that rises with every write at `path`, and when that was.
    pub(crate) fn version(&self, change: &str, path: &str) -> io::Result<(i64, SystemTime)> {
        let (version, written): (i64, i64) = self
            .connection
            .prepare_cached("SELECT id, written FROM records WHERE change = ? AND path = ?")
            .and_then(|mut query| {
                query
                    .query_row([change, path], |row| Ok((row.get(0)?, row.get(1)?)))
                    .optional()
            })
            .map_err(failed)?
            .ok_or_else(missing)?;
        let distance = Duration::from_nanos(written.unsigned_abs());
        let written = if written.is_negative() {
            UNIX_EPOCH - distance
        } else {
            UNIX_EPOCH + distance
        };
        Ok((version, written))
    }

    /// Whether anything is at `path` of `change`, a folder included.
    pub(crate) fn exists(&self, change: &str, path: &str) -> io::Result<bool> {
        self.connection
            .prepare_cached(
                "SELECT EXISTS (SELECT 1 FROM records WHERE change = ?1
                 AND (path = ?2 OR path >= ?2 || '/' AND path < ?2 || '0'))",
            )
            .and_then(|mut query| query.query_row([change, path], |row| row.get(0)))
            .map_err(failed)
    }

    /// Every path of `change` that lies in `folder`, relative to it.
    pub(crate) fn paths(&self, change: &str, folder: &str) -> io::Result<Vec<String>> {
        let prefix = if folder.is_empty() {
            String::new()
        } else {
            format!("{folder}/")
        };
        let mut query = self
            .connection
            .prepare_cached("SELECT path FROM records WHERE change = ? ORDER BY path")
            .map_err(failed)?;
        let paths = query
            .query_map([change], |row| row.get::<_, String>(0))
            .map_err(failed)?;
        let mut inside = Vec::new();
        for path in paths {
            let path = path.map_err(failed)?;
            inside.extend(path.strip_prefix(&prefix).map(str::to_owned));
        }
        Ok(inside)
    }

    /// The names directly in `folder` of `change`, in byte order.
    pub(crate) fn names(&self, change: &str, folder: &str) -> io::Result<BTreeSet<String>> {
        Ok(self
            .paths(change, folder)?
            .iter()
            .filter_map(|path| path.split('/').next().map(str::to_owned))
            .collect())
    }

    /// Replaces what is at `path` with `bytes`, written at `at`.
    pub(crate) fn write(
        &self,
        change: &str,
        path: &str,
        bytes: &[u8],
        at: SystemTime,
    ) -> io::Result<()> {
        self.together(|| {
            if is_stream(path) {
                self.execute(
                    "DELETE FROM events WHERE change = ? AND stream = ?",
                    change,
                    path,
                )?;
                for line in bytes.split_inclusive(|byte| *byte == b'\n') {
                    self.add_line(change, path, line)?;
                }
                self.touch(change, path, None, at)?;
            } else {
                self.touch(change, path, Some(bytes), at)?;
            }
            Ok(())
        })
    }

    /// Writes `bytes` at `path` when nothing is there.
    pub(crate) fn create_record(&self, change: &str, path: &str, bytes: &[u8]) -> io::Result<()> {
        self.together(|| {
            if self.exists(change, path)? {
                return Err(io::Error::from(ErrorKind::AlreadyExists));
            }
            self.write(change, path, bytes, SystemTime::now())
        })
    }

    /// Appends `line` and a newline to the stream at `path`.
    pub(crate) fn append(&self, change: &str, path: &str, line: &str) -> io::Result<()> {
        if line.contains('\n') {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "a line appended to a file must not hold a newline",
            ));
        }
        self.together(|| {
            self.add_line(change, path, format!("{line}\n").as_bytes())?;
            self.touch(change, path, None, SystemTime::now())
        })
    }

    /// Moves what is at `from` to `to`, in place of what is there.
    pub(crate) fn rename(&self, change: &str, from: &str, to: &str) -> io::Result<()> {
        self.together(|| {
            let bytes = self.read(change, from)?;
            let (_, written) = self.version(change, from)?;
            self.write(change, to, &bytes, written)?;
            self.remove(change, from)
        })
    }

    /// Removes what is at `path`.
    pub(crate) fn remove(&self, change: &str, path: &str) -> io::Result<()> {
        self.together(|| {
            if self.execute(
                "DELETE FROM records WHERE change = ? AND path = ?",
                change,
                path,
            )? == 0
            {
                return Err(missing());
            }
            self.execute(
                "DELETE FROM events WHERE change = ? AND stream = ?",
                change,
                path,
            )?;
            Ok(())
        })
    }

    /// Runs one statement about `path` of `change`.
    fn execute(&self, sql: &str, change: &str, path: &str) -> io::Result<usize> {
        self.connection
            .prepare_cached(sql)
            .and_then(|mut query| query.execute([change, path]))
            .map_err(failed)
    }

    /// Adds one line at the end of a stream.
    fn add_line(&self, change: &str, path: &str, line: &[u8]) -> io::Result<()> {
        self.connection
            .prepare_cached(
                "INSERT INTO events SELECT ?1, ?2, coalesce(max(number), 0) + 1,
                 coalesce((SELECT start + length(line) FROM events
                  WHERE change = ?1 AND stream = ?2 ORDER BY number DESC LIMIT 1), 0), ?3
                 FROM events WHERE change = ?1 AND stream = ?2",
            )
            .and_then(|mut query| query.execute(params![change, path, line]))
            .map_err(failed)
            .map(|_| ())
    }

    /// Gives `path` of `change` a new row, with `text` unless it is a stream.
    fn touch(
        &self,
        change: &str,
        path: &str,
        text: Option<&[u8]>,
        at: SystemTime,
    ) -> io::Result<()> {
        self.connection
            .prepare_cached(
                "INSERT OR REPLACE INTO records (change, path, written, text) VALUES (?, ?, ?, ?)",
            )
            .and_then(|mut query| query.execute(params![change, path, nanoseconds(at), text]))
            .map_err(failed)
            .map(|_| ())
    }
}
