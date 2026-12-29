//! A scratch project holding the `history`, `files` and `spec-tables` fixtures.
//!
//! The two read model update tests share this module. Each scratch project is
//! unique under the target's temp directory and starts with every file old
//! enough for a build to trust its modification time.

#![allow(
    dead_code,
    reason = "the two read model update tests share this module and each uses one subset of its helpers"
)]

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use osq_kernel_storage::{ChangeEntry, Location};
use osq_kernel_storage::{HISTORY_TABLES, HistoryTable, list_changes};
use rusqlite::Connection;
use rusqlite::types::Value;

/// The next scratch project number in this test binary.
static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A modification time old enough for a build to trust.
#[must_use]
pub fn old_time() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_000_000_000)
}

/// The directory holding every fixture project.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// One fresh scratch project holding the combined fixtures.
pub struct ScratchProject {
    /// The project root.
    root: PathBuf,
}

impl ScratchProject {
    /// Copies the three fixtures into a fresh scratch root and ages its files.
    #[must_use]
    pub fn new(test: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("history_project")
            .join(format!("{test}-{}", NEXT.fetch_add(1, Ordering::SeqCst)));
        let _ = fs::remove_dir_all(&root);
        for fixture in ["history", "files", "spec-tables"] {
            copy_tree(&fixtures().join(fixture), &root);
        }
        let project = Self { root };
        project.age_all();
        project
    }

    /// The scratch project root.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.root
    }

    /// A database path beside the scratch project's cache folder, creating it.
    #[must_use]
    pub fn db_path(&self, name: &str) -> PathBuf {
        let cache = self.root.join(".osq");
        fs::create_dir_all(&cache).expect("create the scratch cache folder");
        cache.join(format!("{name}.sqlite"))
    }

    /// Writes a file under the scratch root, creating its parents.
    pub fn write(&self, relative: &str, text: &str) -> PathBuf {
        let path = self.root.join(relative);
        write_file(&path, text);
        path
    }

    /// Writes a file under the scratch root and sets its modification time.
    pub fn write_at(&self, relative: &str, text: &str, time: SystemTime) -> PathBuf {
        let path = self.write(relative, text);
        set_modified(&path, time);
        path
    }

    /// Sets the modification time of a file under the scratch root.
    pub fn set_modified(&self, relative: &str, time: SystemTime) {
        set_modified(&self.root.join(relative), time);
    }

    /// Removes a folder under the scratch root.
    pub fn remove_dir(&self, relative: &str) {
        fs::remove_dir_all(self.root.join(relative)).expect("remove the scratch folder");
    }

    /// Sets every file under the scratch root to the old time.
    pub fn age_all(&self) {
        age_tree(&self.root, old_time());
    }

    /// Copies a folder under the scratch root, aging the copy.
    pub fn copy_folder(&self, from: &str, to: &str) {
        let target = self.root.join(to);
        copy_tree(&self.root.join(from), &target);
        age_tree(&target, old_time());
    }

    /// Every archived and rejected change folder, in listing order.
    #[must_use]
    pub fn entries(&self) -> Vec<ChangeEntry> {
        list_changes(&self.root)
            .into_iter()
            .filter(|entry| entry.location != Location::Active)
            .collect()
    }

    /// Every change folder, active included, in listing order.
    #[must_use]
    pub fn all_entries(&self) -> Vec<ChangeEntry> {
        list_changes(&self.root)
    }
}

/// Reads every table of `HISTORY_TABLES`, in insertion order.
#[must_use]
pub fn all_rows(db_path: &Path) -> Vec<Vec<Vec<Value>>> {
    let connection = Connection::open(db_path).expect("open the scratch read model");
    HISTORY_TABLES
        .iter()
        .map(|table| table_rows(&connection, table))
        .collect()
}

/// Reads one history table's rows in insertion order.
fn table_rows(connection: &Connection, table: &HistoryTable) -> Vec<Vec<Value>> {
    let sql = format!(
        "SELECT {} FROM {} ORDER BY rowid",
        table.columns.join(", "),
        table.name
    );
    let mut statement = connection
        .prepare(&sql)
        .expect("prepare the history table query");
    let width = table.columns.len();
    let mapped = statement
        .query_map([], |row| {
            (0..width)
                .map(|index| row.get::<_, Value>(index))
                .collect::<rusqlite::Result<Vec<Value>>>()
        })
        .expect("query the history table rows");
    mapped
        .map(|row| row.expect("read one history table row"))
        .collect()
}

/// Reads the `changes` titles and `notices` outcomes keyed by change folder.
#[must_use]
pub fn texts(
    db_path: &Path,
) -> (
    BTreeMap<String, Option<String>>,
    BTreeMap<String, Vec<String>>,
) {
    let connection = Connection::open(db_path).expect("open the scratch read model");
    let titles = read_pairs(
        &connection,
        "SELECT folder, title FROM changes ORDER BY rowid",
    );
    let mut outcomes: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut statement = connection
        .prepare("SELECT change, outcome FROM notices ORDER BY rowid")
        .expect("prepare the notices query");
    let mapped = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .expect("query the notices rows");
    for row in mapped {
        let (change, outcome) = row.expect("read one notices row");
        outcomes.entry(change).or_default().push(outcome);
    }
    (titles, outcomes)
}

/// Reads the ordered text pairs of one two-column query.
fn read_pairs(connection: &Connection, sql: &str) -> BTreeMap<String, Option<String>> {
    let mut map = BTreeMap::new();
    let mut statement = connection
        .prepare(sql)
        .expect("prepare the text pair query");
    let mapped = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        })
        .expect("query the text pairs");
    for row in mapped {
        let (key, value) = row.expect("read one text pair");
        map.insert(key, value);
    }
    map
}

/// Copies one file or directory tree, merging into an existing destination.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create the copied folder");
    for entry in fs::read_dir(from).expect("read the fixture folder") {
        let entry = entry.expect("read one fixture entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("read the entry type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("create the copied file's folder");
            }
            fs::copy(entry.path(), &target).expect("copy the fixture file");
        }
    }
}

/// Writes one file, creating its parent folders.
fn write_file(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create the written file's folder");
    }
    fs::write(path, text).expect("write the scratch file");
}

/// Sets one file's modification time.
fn set_modified(path: &Path, time: SystemTime) {
    let file = File::options()
        .write(true)
        .open(path)
        .expect("open the scratch file");
    file.set_modified(time)
        .expect("set the scratch file's time");
}

/// Sets every file under `dir` to `time`.
fn age_tree(dir: &Path, time: SystemTime) {
    for entry in fs::read_dir(dir).expect("read the scratch folder") {
        let entry = entry.expect("read one scratch entry");
        if entry.file_type().expect("read the entry type").is_dir() {
            age_tree(&entry.path(), time);
        } else {
            set_modified(&entry.path(), time);
        }
    }
}
