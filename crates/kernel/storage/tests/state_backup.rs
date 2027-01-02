//! Proves a project's database is backed up once for each day it changed.

mod database_project;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use database_project::{at_home, database_file, move_into_database};
use osq_kernel_storage::{
    BackupRule, ChangeState, StateRecord, back_up_state, backup_folder, day_of,
};

/// A day in the middle of 2026, by how many days later it is.
fn day(later: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_782_000_000 + later * 86_400)
}

/// The names in `folder`, sorted.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .expect("read the folder")
        .map(|entry| {
            let name = entry.expect("read the entry").file_name();
            name.to_string_lossy().into_owned()
        })
        .collect();
    names.sort();
    names
}

/// A project with one change, its state in the database `id`.
fn project(home: &Path, id: &str) -> (PathBuf, ChangeState) {
    let root = home.join("project");
    let change = root.join("openspec/changes/001-a");
    fs::create_dir_all(change.join(".run/done")).expect("create the change");
    fs::write(change.join(".run/approved"), "first").expect("approve the change");
    move_into_database(home, &root, id);
    (root, ChangeState::at(&change))
}

/// The rule that keeps `keep` backups in `folder`.
fn rule(folder: Option<PathBuf>, keep: usize) -> BackupRule {
    BackupRule { folder, keep }
}

/// Proves which days get a backup and which backups stay.
///
/// Covers: rust-storage/a-backup-a-day
#[test]
fn backup_a_day() {
    at_home("backup_a_day", |home| {
        let (root, state) = project(home, "daily");
        let rule = rule(None, 2);
        let folder = home.join(".osq/projects/daily/backups");
        assert_eq!(backup_folder(&root, &rule), Some(folder.clone()));
        let back_up = |later| back_up_state(&root, &rule, day(later)).expect("back up");
        assert_eq!(day_of(day(0)), "2026-06-21");
        let first = folder.join("2026-06-21.db");
        assert_eq!(back_up(0), Some(first.clone()));
        assert_eq!(names(&folder), ["2026-06-21.db"]);

        state.write(StateRecord::Approval, "second").expect("write");
        assert_eq!(back_up(0), None, "one a day");
        assert_eq!(back_up(1), Some(folder.join("2026-06-22.db")));
        assert_eq!(back_up(2), None, "nothing changed");

        fs::write(folder.join("0000-notes.db"), "kept").expect("write another file");
        state.write(StateRecord::Approval, "third").expect("write");
        assert_eq!(back_up(3), Some(folder.join("2026-06-24.db")));
        assert_eq!(
            names(&folder),
            ["0000-notes.db", "2026-06-22.db", "2026-06-24.db"],
            "the oldest one goes"
        );
    });
}

/// Proves a backup put in place of the database gives the state of its day.
///
/// Covers: rust-storage/a-backup-put-back
#[test]
fn backup_put_back() {
    if let Some(home) = std::env::var_os("OSQ_TEST_RESTORED") {
        let root = Path::new(&home).join("project");
        let state = ChangeState::at(&root.join("openspec/changes/001-a"));
        assert_eq!(state.read(StateRecord::Approval).as_deref(), Some("first"));
        state.write(StateRecord::Approval, "again").expect("write");
        assert_eq!(state.read(StateRecord::Approval).as_deref(), Some("again"));
        return;
    }
    at_home("backup_put_back", |home| {
        let (root, state) = project(home, "restored");
        let elsewhere = home.join("disk");
        let rule = rule(Some(elsewhere.clone()), 5);
        let backup = back_up_state(&root, &rule, day(0)).expect("back up");
        let expected = elsewhere.join("restored/2026-06-21.db");
        assert_eq!(backup, Some(expected.clone()));
        state.write(StateRecord::Approval, "second").expect("write");

        let file = database_file(home, "restored");
        for end in ["db-wal", "db-shm"] {
            let _ = fs::remove_file(file.with_extension(end));
        }
        fs::copy(&expected, &file).expect("put the backup back");
        let run = std::process::Command::new(std::env::current_exe().expect("a test binary"))
            .args(["--exact", "backup_put_back"])
            .env("OSQ_TEST_RESTORED", home)
            .output()
            .expect("read the project with the backup");
        let text = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success(), "{text}");
    });
}

/// Proves a project of files has no backup, and a failure leaves none.
///
/// Covers: rust-storage/no-backup
#[test]
fn no_backup() {
    at_home("no_backup", |home| {
        let files = home.join("files");
        fs::create_dir_all(files.join("openspec")).expect("create a project of files");
        let next_to_it = rule(None, 5);
        assert_eq!(backup_folder(&files, &next_to_it), None);
        assert_eq!(
            back_up_state(&files, &next_to_it, day(0)).expect("no error"),
            None
        );

        let (root, _) = project(home, "failing");
        fs::write(home.join("file"), "").expect("write a file");
        let in_a_file = rule(Some(home.join("file")), 5);
        back_up_state(&root, &in_a_file, day(0)).expect_err("a file holds no backup");

        let elsewhere = home.join("elsewhere");
        let folder = elsewhere.join("failing");
        let taken = folder.join(format!("unfinished-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("create the folder");
        fs::write(&taken, "something else").expect("write in the way");
        let elsewhere = rule(Some(elsewhere), 5);
        back_up_state(&root, &elsewhere, day(0)).expect_err("a file is in the way");
        assert_eq!(names(&folder), Vec::<String>::new(), "nothing is left");
        back_up_state(&root, &elsewhere, day(0)).expect("the next one works");
        assert_eq!(names(&folder), ["2026-06-21.db"]);
    });
}
