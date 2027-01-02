//! Proves osq knows which ended tasks still miss their commit.

mod database_project;

use std::fs;
use std::path::Path;
use std::time::Duration;

use database_project::{at_home, database_file, move_into_database};
use osq_core::event::RejectedData;
use osq_core::{Envelope, Event};
use osq_kernel_storage::{
    ChangeState, EventStream, StateRecord, StateTask, folder_of_state, import_state,
    is_state_in_database, state_in_database, stored_change_files,
};

/// The change the tests use.
const CHANGE: &str = "openspec/changes/001-one";

/// A project whose one change has the state files `files`.
fn project(home: &Path, files: &[&str]) -> std::path::PathBuf {
    let root = home.join("project");
    for file in files {
        let path = root.join(CHANGE).join(".run").join(file);
        fs::create_dir_all(path.parent().expect("a file has a folder")).expect("create the folder");
        fs::write(path, "x\n").expect("write the record");
    }
    root
}

/// Proves which tasks miss their commit as records and notes are written.
///
/// Covers: rust-storage/tasks-without-their-commit
#[test]
fn tasks_without_their_commit() {
    at_home("tasks_without_their_commit", |home| {
        let root = project(
            home,
            &["done/1", "dead/2.md", "dead/2.patch", "dead/3.1.md"],
        );
        assert!(!is_state_in_database(&root));
        assert_eq!(
            state_in_database(&root.join(CHANGE).join(".run/done/1")),
            None
        );
        move_into_database(home, &root, "notes");
        assert!(is_state_in_database(&root));
        let state = ChangeState::at(&root.join(CHANGE));
        assert_eq!(state.uncommitted_tasks(), [], "files were committed");

        let write = |record| state.write(record, "y").expect("write the record");
        write(StateRecord::Done("10"));
        write(StateRecord::Done("9"));
        write(StateRecord::Dead("2"));
        write(StateRecord::Dead("change"));
        assert_eq!(
            state.uncommitted_tasks(),
            [
                StateTask::Dead(String::from("2")),
                StateTask::Done(String::from("9")),
                StateTask::Done(String::from("10")),
            ],
            "in task order, without the whole change"
        );
        state
            .note_commit(StateRecord::Done("9"))
            .expect("note the commit");
        state
            .note_commit(StateRecord::Dead("2"))
            .expect("note the commit");
        assert_eq!(
            state.uncommitted_tasks(),
            [StateTask::Done(String::from("10"))]
        );
        std::thread::sleep(Duration::from_millis(5));
        write(StateRecord::Done("9"));
        let retry = Envelope {
            timestamp: String::from("2026-12-31T10:00:00.000Z"),
            event: Event::Rejected(RejectedData {
                reason: String::from("retry"),
            }),
        };
        state
            .keep(&[StateRecord::Dead("2")], 1, EventStream::Task("2"), &retry)
            .expect("keep the dead record");
        assert_eq!(
            state.uncommitted_tasks(),
            [
                StateTask::Done(String::from("9")),
                StateTask::Done(String::from("10")),
            ],
            "a record written after its note misses its commit again"
        );
        let tasks = state.uncommitted_tasks();
        assert_eq!(tasks[0].record(), StateRecord::Done("9"));
        assert_eq!(
            StateTask::Dead(String::from("4")).record(),
            StateRecord::Dead("4")
        );
    });
}

/// Proves notes stay out of an export, and that a path's text is given.
///
/// Covers: rust-storage/notes-stay-out-of-an-export
#[test]
fn notes_stay_out() {
    at_home("notes_stay_out", |home| {
        let root = project(home, &["done/1", "approved"]);
        let change = root.join(CHANGE);
        let before = stored_change_files(&change).expect("read the files");
        move_into_database(home, &root, "export");
        assert_eq!(stored_change_files(&change).expect("read the rows"), before);
        assert_eq!(
            state_in_database(&change.join(".run/approved")),
            Some(Some(String::from("x\n")))
        );
        assert_eq!(state_in_database(&change.join(".run/base")), Some(None));
        assert_eq!(state_in_database(&change.join(".run/logs/1.log")), None);
        assert_eq!(state_in_database(&change.join("proposal.md")), None);
        assert_eq!(
            folder_of_state("openspec/changes/001-a/.run/done/1"),
            "openspec/changes/001-a"
        );
        assert_eq!(folder_of_state("src/main.rs"), "src/main.rs");
        assert!(import_state(&root, &database_file(home, "other")).is_ok());
    });
}
