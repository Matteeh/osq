//! Proves a project's state files move into a new database byte for byte.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use osq_kernel_storage::{ImportCount, import_state};
use rusqlite::Connection;

/// A fresh scratch folder for one test.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("state_import")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the scratch folder");
    folder
}

/// Writes a file with bytes, creating its parent folders.
fn write(path: &Path, bytes: &[u8]) -> PathBuf {
    fs::create_dir_all(path.parent().expect("get the file's parent"))
        .expect("create the file's parent");
    fs::write(path, bytes).expect("write the file");
    path.to_path_buf()
}

/// Gives the modification time of `path` in nanoseconds since 1970.
fn written_ns(path: &Path) -> i64 {
    let time = fs::metadata(path)
        .expect("read the file's metadata")
        .modified()
        .expect("read the file's modification time");
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_nanos()).expect("the time fits in i64"),
        Err(error) => -i64::try_from(error.duration().as_nanos()).expect("the time fits in i64"),
    }
}

/// Reads the records table in change and path order.
fn records(file: &Path) -> Vec<(String, String, i64, Option<Vec<u8>>)> {
    let connection = Connection::open(file).expect("open the database");
    let mut statement = connection
        .prepare("SELECT change, path, written, text FROM records ORDER BY change, path")
        .expect("prepare the records query");
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Option<Vec<u8>>>(3)?,
            ))
        })
        .expect("query the records");
    rows.map(|row| row.expect("read one record")).collect()
}

/// Reads the events table in change, stream and number order.
fn events(file: &Path) -> Vec<(String, String, i64, i64, Vec<u8>)> {
    let connection = Connection::open(file).expect("open the database");
    let mut statement = connection
        .prepare(
            "SELECT change, stream, number, start, line FROM events \
             ORDER BY change, stream, number",
        )
        .expect("prepare the events query");
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, Vec<u8>>(4)?,
            ))
        })
        .expect("query the events");
    rows.map(|row| row.expect("read one event")).collect()
}

/// The source files of the imported fixture project.
struct Sources {
    /// The project's approval record.
    project_record: PathBuf,
    /// The active change's approval marker.
    approved: PathBuf,
    /// The active change's event stream.
    stream: PathBuf,
    /// The archived change's manifest.
    manifest: PathBuf,
}

/// The event stream's bytes, with a last line that has no newline.
const STREAM_BYTES: &[u8] = b"{\"type\":\"started\"}\n{\"type\":\"done\"}";

/// Writes the fixture project's state and working files.
fn write_sources(project: &Path) -> Sources {
    let project_record = write(
        &project.join("openspec/.run/queue-approval.md"),
        b"approved\n",
    );
    let active = project.join("openspec/changes/001-active");
    let approved = write(&active.join(".run/approved"), b"sha256:abc\n");
    let stream = write(&active.join(".run/events/1.jsonl"), STREAM_BYTES);
    write(&active.join(".run/logs/1.log"), b"log\n");
    write(
        &active.join(".run/running/1.process.json"),
        b"{\"pid\":1}\n",
    );
    write(&active.join(".run/delivery.lock"), b"lock\n");
    write(&active.join(".run/.gitignore"), b"*\n");
    write(&active.join("proposal.md"), b"# Proposal\n");
    let archived = project.join("openspec/changes/archive/002-old");
    let manifest = write(&archived.join(".run/manifest.json"), b"{\"x\":1}\n");
    write(&archived.join("proposal.md"), b"# Old\n");
    Sources {
        project_record,
        approved,
        stream,
        manifest,
    }
}

/// Gives the records rows the fixture import should hold.
fn expected_records(sources: &Sources) -> Vec<(String, String, i64, Option<Vec<u8>>)> {
    vec![
        (
            String::new(),
            String::from("queue-approval.md"),
            written_ns(&sources.project_record),
            Some(b"approved\n".to_vec()),
        ),
        (
            String::from("001-active"),
            String::from("approved"),
            written_ns(&sources.approved),
            Some(b"sha256:abc\n".to_vec()),
        ),
        (
            String::from("001-active"),
            String::from("events/1.jsonl"),
            written_ns(&sources.stream),
            None,
        ),
        (
            String::from("002-old"),
            String::from("manifest.json"),
            written_ns(&sources.manifest),
            Some(b"{\"x\":1}\n".to_vec()),
        ),
    ]
}

/// Gives the events rows the fixture import should hold.
fn expected_events() -> Vec<(String, String, i64, i64, Vec<u8>)> {
    let first_line = b"{\"type\":\"started\"}\n";
    vec![
        (
            String::from("001-active"),
            String::from("events/1.jsonl"),
            1,
            0,
            first_line.to_vec(),
        ),
        (
            String::from("001-active"),
            String::from("events/1.jsonl"),
            2,
            i64::try_from(first_line.len()).expect("the line length fits"),
            b"{\"type\":\"done\"}".to_vec(),
        ),
    ]
}

/// Proves the database's version, journal and tables.
fn assert_database_setup(file: &Path) {
    let connection = Connection::open(file).expect("open the database");
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("read the user version");
    assert_eq!(version, 1, "the database's table version");
    let journal: String = connection
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .expect("read the journal mode");
    assert_eq!(journal.to_lowercase(), "wal", "the database's journal mode");
    let mut statement = connection
        .prepare(
            "SELECT name FROM sqlite_master \
             WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )
        .expect("prepare the table query");
    let tables: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .expect("query the tables")
        .map(|row| row.expect("read one table name"))
        .collect();
    assert_eq!(
        tables,
        vec![
            String::from("events"),
            String::from("owner"),
            String::from("records")
        ]
    );
}

/// Proves every source file is still on disk with its bytes.
fn assert_sources_kept(sources: &Sources) {
    let kept: BTreeMap<&Path, &[u8]> = [
        (sources.project_record.as_path(), b"approved\n".as_slice()),
        (sources.approved.as_path(), b"sha256:abc\n".as_slice()),
        (sources.stream.as_path(), STREAM_BYTES),
        (sources.manifest.as_path(), b"{\"x\":1}\n".as_slice()),
    ]
    .into_iter()
    .collect();
    for (path, bytes) in kept {
        assert_eq!(fs::read(path).expect("the source file reads"), bytes);
    }
}

/// Proves the project's state files move into a new database and stay put.
///
/// Covers: rust-storage/an-import
#[test]
fn an_import() {
    let root = scratch("an_import");
    let project = root.join("project");
    let file = root.join("target").join("osq.db");
    let sources = write_sources(&project);

    let count = import_state(&project, &file).expect("import the project");
    assert_eq!(
        count,
        ImportCount {
            changes: 2,
            files: 4,
        }
    );
    assert_eq!(count.clone(), count, "the count clones");
    assert!(
        !format!("{count:?}").is_empty(),
        "the count has a debug form"
    );
    assert!(file.is_file(), "the database is there");
    assert!(
        file.parent()
            .expect("the database's folder")
            .join("changed")
            .is_dir(),
        "the wake folder is next to the database"
    );
    assert_eq!(records(&file), expected_records(&sources));
    assert_eq!(events(&file), expected_events());
    assert_database_setup(&file);
    assert_sources_kept(&sources);
}

/// Proves working files stay out of the database and running markers stay in.
///
/// Covers: rust-storage/an-import
#[test]
fn working_files_stay_files() {
    let root = scratch("working_files_stay_files");
    let project = root.join("project");
    let file = root.join("osq.db");
    let change = project.join("openspec/changes/001-a");
    write(
        &project.join("openspec/.run/queue-approval.md"),
        b"project\n",
    );
    write(&project.join("openspec/.run/logs/1.log"), b"log\n");
    let approved = write(&change.join(".run/approved"), b"approved\n");
    fs::File::options()
        .write(true)
        .open(&approved)
        .expect("open the approval marker")
        .set_modified(UNIX_EPOCH - Duration::from_secs(1))
        .expect("set the approval marker's time");
    write(&change.join(".run/running/1.pid"), b"1\n");
    write(&change.join(".run/running/2.pid.adopting"), b"2\n");
    write(&change.join(".run/events/empty.jsonl"), b"");
    write(&change.join(".run/logs/1.log"), b"log\n");
    write(&change.join(".run/output/1.txt"), b"output\n");
    write(&change.join(".run/delivery.lock"), b"lock\n");
    write(&change.join(".run/.gitignore"), b"*\n");
    write(&change.join(".run/running/3.process.json"), b"process\n");
    write(&change.join(".run/running/nested/1.pid"), b"nested\n");
    let working_only = project.join("openspec/changes/002-workers");
    write(&working_only.join(".run/logs/1.log"), b"log\n");
    write(&working_only.join("proposal.md"), b"# Workers\n");
    let bare = project.join("openspec/changes/003-bare");
    write(&bare.join("proposal.md"), b"# Bare\n");

    let count = import_state(&project, &file).expect("import the project");
    assert_eq!(
        count,
        ImportCount {
            changes: 1,
            files: 5,
        }
    );
    let rows = records(&file);
    let paths: Vec<(String, String)> = rows
        .iter()
        .map(|(change, path, _, _)| (change.clone(), path.clone()))
        .collect();
    assert_eq!(
        paths,
        vec![
            (String::new(), String::from("queue-approval.md")),
            (String::from("001-a"), String::from("approved")),
            (String::from("001-a"), String::from("events/empty.jsonl")),
            (String::from("001-a"), String::from("running/1.pid")),
            (
                String::from("001-a"),
                String::from("running/2.pid.adopting")
            ),
        ]
    );
    let empty = rows
        .iter()
        .find(|(_, path, _, _)| path == "events/empty.jsonl")
        .expect("the empty stream");
    assert_eq!(empty.3, None, "an empty stream has no text");
    let approval = rows
        .iter()
        .find(|(_, path, _, _)| path == "approved")
        .expect("the approval marker");
    assert_eq!(approval.2, -1_000_000_000, "a time before 1970 is negative");
    assert!(events(&file).is_empty(), "an empty stream has no lines");
}

/// Proves a stopped import leaves nothing and an existing database stays.
///
/// Covers: rust-storage/an-import-that-stops
#[test]
fn an_import_that_stops() {
    let root = scratch("an_import_that_stops");
    let project = root.join("project");
    let target = root.join("target");
    let file = target.join("osq.db");
    let archived = project.join("openspec/changes/archive/001-same");
    write(&archived.join(".run/approved"), b"archived\n");
    let rejected = project.join("openspec/changes/rejected/001-same");
    write(&rejected.join(".run/approved"), b"rejected\n");

    let error = import_state(&project, &file).expect_err("two changes with one name stop it");
    assert_eq!(error.file, rejected, "the error names the second change");
    assert_eq!(error.message, "two changes have this name");
    assert_eq!(
        error.to_string(),
        format!("{}: {}", error.file.display(), error.message)
    );
    assert!(target.is_dir(), "the target folder is left");
    assert!(
        fs::read_dir(&target)
            .expect("list the target folder")
            .next()
            .is_none(),
        "the target folder is empty"
    );
    assert!(!file.exists(), "no database is left");
    assert!(!target.join("osq.db-wal").exists(), "no WAL is left");
    assert!(!target.join("changed").exists(), "no wake folder is left");

    fs::remove_dir_all(project.join("openspec/changes/rejected"))
        .expect("remove the duplicate change");
    let count = import_state(&project, &file).expect("a new try works");
    assert_eq!(
        count,
        ImportCount {
            changes: 1,
            files: 1,
        }
    );
    assert_eq!(records(&file).len(), 1);

    write(&project.join("openspec/.run/queue-approval.md"), b"new\n");
    let before = fs::read(&file).expect("read the database before");
    let error = import_state(&project, &file).expect_err("an existing database stops it");
    assert_eq!(error.file, file, "the error names the database file");
    assert!(!error.message.is_empty(), "the error says what is wrong");
    assert_eq!(
        error.to_string(),
        format!("{}: {}", file.display(), error.message)
    );
    assert_eq!(
        fs::read(&file).expect("read the database after"),
        before,
        "the existing database is unchanged"
    );
    assert_eq!(records(&file).len(), 1, "no new record is stored");
    assert!(target.join("changed").is_dir(), "the wake folder stays");
}
