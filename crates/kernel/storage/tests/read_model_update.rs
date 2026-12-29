//! Proves the read model update rules: kept rows, freshness, shared facts,
//! failed updates and builds at the same time.

mod history_project;

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::{Barrier, mpsc};
use std::thread;
use std::time::{Duration, SystemTime};

use history_project::{ScratchProject, all_rows, old_time, texts};
use osq_kernel_storage::build_read_model;
use osq_kernel_storage::model::ReadModelError;
use rusqlite::Connection;
use rusqlite::params;

/// The text written over every title and outcome to tell kept rows apart.
const MARKER: &str = "written over";

/// A modification time relative to the build under test.
#[derive(Clone, Copy)]
enum When {
    /// At the time of the build.
    AtBuild,
    /// One hour after the build.
    After,
    /// One hour before the build.
    Before,
}

/// Overwrites every `changes` title and `notices` outcome with `marker`.
fn tamper(db_path: &Path, marker: &str) {
    let connection = Connection::open(db_path).expect("open the scratch read model");
    connection
        .execute("UPDATE changes SET title = ?1", params![marker])
        .expect("overwrite the change titles");
    connection
        .execute("UPDATE notices SET outcome = ?1", params![marker])
        .expect("overwrite the notice outcomes");
}

/// Asserts `folders` have fresh text and every other folder still has the marker.
fn assert_marked_for_others(db_path: &Path, folders: &[&str]) {
    let (titles, outcomes) = texts(db_path);
    for (folder, title) in &titles {
        if !folders.contains(&folder.as_str()) {
            assert_eq!(
                title.as_deref(),
                Some(MARKER),
                "title of {folder} stays written over"
            );
        }
    }
    for (folder, list) in &outcomes {
        if !folders.contains(&folder.as_str()) {
            assert!(
                list.iter().all(|outcome| outcome == MARKER),
                "notices of {folder} stay written over"
            );
        }
    }
}

/// Asserts the marker is gone from each named folder's rows.
fn assert_fresh_for(db_path: &Path, folders: &[&str]) {
    let (titles, outcomes) = texts(db_path);
    for folder in folders {
        if let Some(title) = titles.get(*folder) {
            assert_ne!(
                title.as_deref(),
                Some(MARKER),
                "title of {folder} is read again"
            );
        }
        if let Some(list) = outcomes.get(*folder) {
            assert!(
                list.iter().all(|outcome| outcome != MARKER),
                "notices of {folder} are read again"
            );
        }
    }
}

/// Asserts no history row holds the marker anywhere.
fn assert_no_marker(db_path: &Path) {
    let (titles, outcomes) = texts(db_path);
    assert!(
        titles
            .values()
            .all(|title| title.as_deref() != Some(MARKER)),
        "no change title holds the marker"
    );
    assert!(
        outcomes.values().flatten().all(|outcome| outcome != MARKER),
        "no notice outcome holds the marker"
    );
}

/// Asserts every change title and notice outcome holds the marker.
fn assert_all_marked(db_path: &Path) {
    let (titles, outcomes) = texts(db_path);
    assert!(!titles.is_empty(), "the model holds changes");
    assert!(!outcomes.is_empty(), "the model holds notices");
    assert!(
        titles
            .values()
            .all(|title| title.as_deref() == Some(MARKER)),
        "every change title holds the marker"
    );
    assert!(
        outcomes.values().flatten().all(|outcome| outcome == MARKER),
        "every notice outcome holds the marker"
    );
}

/// Proves an unchanged build writes nothing and changed changes lose the marker.
///
/// Covers: rust-storage/unchanged-changes-keep-their-rows
#[test]
fn unchanged_changes_keep_their_rows() {
    let project = ScratchProject::new("unchanged");
    let db = project.db_path("model");
    build_read_model(project.path(), &db).expect("the first model builds");
    tamper(&db, MARKER);
    let (titles_before, outcomes_before) = texts(&db);

    let before = fs::read(&db).expect("read the database bytes");
    build_read_model(project.path(), &db).expect("the unchanged model builds");
    assert_eq!(
        fs::read(&db).expect("read the database bytes"),
        before,
        "an unchanged build leaves the file byte for byte"
    );

    let proposal = "openspec/changes/archive/002-bare/proposal.md";
    let original = fs::read_to_string(project.path().join(proposal)).expect("read the proposal");
    let replacement = original.replace("Bare", "Bake");
    assert_eq!(
        replacement.len(),
        original.len(),
        "the replacement is the same size"
    );
    project.write_at(proposal, &replacement, old_time() + Duration::from_secs(60));
    project.write_at(
        "openspec/changes/archive/001-planned/.run/logs/deep/note.txt",
        "deep\n",
        old_time() + Duration::from_secs(60),
    );
    fs::remove_file(
        project
            .path()
            .join("openspec/changes/archive/001-run/tasks/2.md"),
    )
    .expect("remove one task file");

    build_read_model(project.path(), &db).expect("the updated model builds");
    let changed = ["001-run", "001-planned", "002-bare"];
    assert_fresh_for(&db, &changed);
    assert_marked_for_others(&db, &changed);
    let (titles_after, outcomes_after) = texts(&db);
    assert_eq!(
        titles_after.len(),
        titles_before.len(),
        "the change rows stay"
    );
    assert_eq!(
        outcomes_after.len(),
        outcomes_before.len(),
        "the notice rows stay"
    );
    assert_eq!(
        outcomes_after.values().map(Vec::len).sum::<usize>(),
        outcomes_before.values().map(Vec::len).sum::<usize>(),
        "every notice row stays"
    );
}

/// Proves one change's proposal time decides whether its rows are kept.
fn freshness_case(label: &str, when: When, keep: bool) {
    let project = ScratchProject::new(label);
    let db = project.db_path("model");
    let proposal = "openspec/changes/archive/002-bare/proposal.md";
    let modified = match when {
        When::AtBuild => SystemTime::now(),
        When::After => SystemTime::now() + Duration::from_secs(3600),
        When::Before => SystemTime::now() - Duration::from_secs(3600),
    };
    project.set_modified(proposal, modified);

    build_read_model(project.path(), &db).expect("the first model builds");
    tamper(&db, MARKER);
    build_read_model(project.path(), &db).expect("the second model builds");

    let (titles, _) = texts(&db);
    let marked = titles.get("002-bare").and_then(|title| title.as_deref()) == Some(MARKER);
    assert_eq!(marked, keep, "keeps rows: {keep}");
    assert_marked_for_others(&db, &["002-bare"]);
}

/// Proves a folder both archived and rejected is always read.
fn duplicate_case() {
    let project = ScratchProject::new("duplicate");
    let db = project.db_path("model");
    build_read_model(project.path(), &db).expect("the first model builds");
    tamper(&db, MARKER);
    project.copy_folder(
        "openspec/changes/archive/002-quiet",
        "openspec/changes/rejected/002-quiet",
    );
    build_read_model(project.path(), &db).expect("the second model builds");

    assert_fresh_for(&db, &["002-quiet"]);
    assert_marked_for_others(&db, &["002-quiet"]);

    project.remove_dir("openspec/changes/rejected/002-quiet");
    tamper(&db, MARKER);
    build_read_model(project.path(), &db).expect("the third model builds");
    assert_fresh_for(&db, &["002-quiet"]);
    assert_marked_for_others(&db, &["002-quiet"]);
}

/// Proves files written at or after the build or too recently are read again.
///
/// Covers: rust-storage/files-written-just-now
#[test]
fn files_written_just_now() {
    freshness_case("at-build", When::AtBuild, false);
    freshness_case("after-build", When::After, false);
    freshness_case("before-build", When::Before, true);
    duplicate_case();
}

/// Proves a shared fact that differs makes the next build read every change.
fn shared_fact_case<F>(label: &str, mutate: F)
where
    F: FnOnce(&ScratchProject, &Path),
{
    let project = ScratchProject::new(label);
    let db = project.db_path("model");
    build_read_model(project.path(), &db).expect("the first model builds");
    tamper(&db, MARKER);
    mutate(&project, &db);

    build_read_model(project.path(), &db).expect("the rebuilt model builds");
    let fresh = project.db_path("fresh");
    build_read_model(project.path(), &fresh).expect("the fresh model builds");
    assert_eq!(
        all_rows(&db),
        all_rows(&fresh),
        "the rows equal a new model"
    );
    assert_no_marker(&db);
}

/// Proves changed labels, ownership, manual edits, basis or database read all.
///
/// Covers: rust-storage/shared-facts-that-differ
#[test]
fn shared_facts_that_differ() {
    shared_fact_case("labels", |project, _| {
        project.write("openspec/trials/validator.json", "{\"001.v1.1\": false}\n");
    });
    shared_fact_case("ownership", |project, _| {
        project.write(
            "openspec/specs/alpha/spec.md",
            "# alpha Specification\n\n## Requirements\n\n### Requirement: Code ownership\n\
             <!-- source: src/alpha/changed/** -->\n\
             The alpha capability SHALL own `src/alpha/changed/**`.\n",
        );
    });
    shared_fact_case("manual", |project, _| {
        project.write(
            "openspec/manual/extra.md",
            "---\nkept_at: \"2026-12-01T00:00:00.000Z\"\npaths:\n  - src/alpha/a.rs\n---\nBy hand.\n",
        );
    });
    shared_fact_case("other-basis", |_project, db| {
        let connection = Connection::open(db).expect("open the scratch read model");
        connection
            .execute("UPDATE model_basis SET basis = 'another'", [])
            .expect("change the basis digest");
    });
    shared_fact_case("missing-basis", |_project, db| {
        let connection = Connection::open(db).expect("open the scratch read model");
        connection
            .execute_batch("DROP TABLE model_basis")
            .expect("drop the basis table");
    });
    shared_fact_case("missing-changes", |_project, db| {
        let connection = Connection::open(db).expect("open the scratch read model");
        connection
            .execute_batch("DROP TABLE model_changes")
            .expect("drop the change stamp table");
    });
    shared_fact_case("repeated-basis", |_project, db| {
        let connection = Connection::open(db).expect("open the scratch read model");
        connection
            .execute(
                "INSERT INTO model_basis (basis) SELECT basis FROM model_basis",
                [],
            )
            .expect("repeat the basis digest");
    });
    shared_fact_case("missing-history-table", |_project, db| {
        let connection = Connection::open(db).expect("open the scratch read model");
        connection
            .execute_batch("DROP TABLE notices")
            .expect("drop one history table");
    });
    shared_fact_case("not-a-database", |_project, db| {
        fs::write(db, b"not a database").expect("write text over the database");
    });
    shared_fact_case("missing-database", |_project, db| {
        fs::remove_file(db).expect("remove the database");
    });
}

/// Proves a refused event line fails the build and leaves the old rows whole.
///
/// Covers: rust-storage/failed-update
#[test]
fn failed_update() {
    let project = ScratchProject::new("failed");
    let db = project.db_path("model");
    build_read_model(project.path(), &db).expect("the first model builds");
    tamper(&db, MARKER);
    let before = fs::read(&db).expect("read the database bytes");

    project.write(
        "openspec/changes/archive/002-quiet/.run/events/99.jsonl",
        "not json\n",
    );
    let error = build_read_model(project.path(), &db).expect_err("the refused line fails");
    assert!(
        matches!(&error, ReadModelError::Storage(_)),
        "error was {error}"
    );
    assert_eq!(
        fs::read(&db).expect("read the database bytes"),
        before,
        "a failed build leaves the file byte for byte"
    );
    assert_all_marked(&db);
}

/// The lock path for one database: `db_path` with `.lock` appended.
fn lock_path(db_path: &Path) -> PathBuf {
    let mut path = db_path.as_os_str().to_os_string();
    path.push(".lock");
    PathBuf::from(path)
}

/// Proves a build waits for the lock file and succeeds once it is free.
fn locked_build_waits() {
    let project = ScratchProject::new("locked");
    let db = project.db_path("model");
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path(&db))
        .expect("open the lock file");
    lock.lock().expect("hold the lock file");
    let (sender, receiver) = mpsc::channel();
    let root = project.path().to_path_buf();
    let path = db.clone();
    let handle = thread::spawn(move || {
        let result = build_read_model(&root, &path);
        let _ = sender.send(result);
    });
    thread::sleep(Duration::from_millis(300));
    assert!(receiver.try_recv().is_err(), "the build waits for the lock");
    lock.unlock().expect("release the lock file");
    let result = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the build ends once the lock is free");
    assert!(result.is_ok(), "the build succeeds: {:?}", result.err());
    handle.join().expect("join the waiting build");
}

/// Proves eight threads building a missing database all succeed.
fn eight_builds_succeed() {
    let project = ScratchProject::new("eight");
    let db = project.db_path("missing");
    let barrier = Barrier::new(8);
    let results = thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let root = project.path();
                let path = &db;
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    build_read_model(root, path)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("join one builder"))
            .collect::<Vec<_>>()
    });
    assert!(
        results.iter().all(Result::is_ok),
        "all eight builds succeed: {:?}",
        results
            .iter()
            .filter_map(|result| result.as_ref().err())
            .collect::<Vec<_>>()
    );
    let fresh = project.db_path("fresh");
    build_read_model(project.path(), &fresh).expect("the fresh model builds");
    assert_eq!(
        all_rows(&db),
        all_rows(&fresh),
        "the rows equal a new model"
    );
}

/// Proves one held lock delays a build and eight builders of one database succeed.
///
/// Covers: rust-storage/builds-at-the-same-time
#[test]
fn builds_at_the_same_time() {
    locked_build_waits();
    eight_builds_succeed();
}
