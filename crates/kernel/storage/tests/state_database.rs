//! Proves a project whose state is in a database acts as one of files.

mod database_project;
mod history_project;

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use database_project::{at_home, database_file, move_into_database};
use history_project::{ScratchProject, all_rows, texts};
use osq_core::event::RejectedData;
use osq_core::{Envelope, Event};
use osq_kernel_storage::{
    ChangeState, EventStream, StateRecord, StoredFile, build_read_model, check_state, list_changes,
    state_wake_folder, stored_change_files, stored_project_files, write_queue_approval,
};
use proptest::prelude::*;
use rusqlite::Connection;

/// The change the write tests use.
const CHANGE: &str = "openspec/changes/001-one";

/// An event whose reason is `reason`.
fn event(reason: &str) -> Envelope {
    Envelope {
        timestamp: String::from("2026-12-31T10:00:00.000Z"),
        event: Event::Rejected(RejectedData {
            reason: reason.to_owned(),
        }),
    }
}

/// A project with one change without state, in a database when `id` is given.
fn project(home: &Path, name: &str, id: Option<&str>) -> PathBuf {
    let root = home.join(name);
    let _ = fs::remove_dir_all(&root);
    let change = root.join(CHANGE);
    fs::create_dir_all(&change).expect("create the change folder");
    fs::write(change.join("proposal.md"), "# One\n").expect("write the proposal");
    if let Some(id) = id {
        let _ = fs::remove_dir_all(home.join(".osq/projects").join(id));
        move_into_database(home, &root, id);
    }
    root
}

/// Every stored file of every change, and those of the project.
fn stored(root: &Path) -> Vec<StoredFile> {
    let mut files = stored_project_files(root).expect("read the project's records");
    for change in list_changes(root) {
        files.extend(stored_change_files(&change.path).expect("read the change's files"));
    }
    files
}

/// Proves a moved project reads the same through every reader of history.
///
/// Covers: rust-storage/a-project-moved-into-a-database
#[test]
fn moved_project_reads_the_same() {
    at_home("moved_project_reads_the_same", |home| {
        let project = ScratchProject::new("moved_project");
        write_queue_approval(project.path(), &[], "me", "2026-12-31").expect("approve the queue");
        let run = project.path().join("openspec/changes/archive/001-run");
        let written = || ChangeState::at(&run).written_at(StateRecord::Done("1"));
        ChangeState::at(&run)
            .write(StateRecord::Done("1"), "x")
            .expect("end the task");
        let done_at = written().expect("the task is done");
        let before_1970 = UNIX_EPOCH - Duration::from_secs(5);
        ChangeState::at(&run)
            .write(StateRecord::Done("2"), "y")
            .expect("end another task");
        fs::File::options()
            .write(true)
            .open(run.join(".run/done/2"))
            .and_then(|file| file.set_modified(before_1970))
            .expect("set an early time");
        let files = stored(project.path());
        let on_files = project.db_path("files");
        build_read_model(project.path(), &on_files).expect("build from files");

        move_into_database(home, project.path(), "moved");
        assert!(files.len() > 20, "the fixtures hold state");
        let back = stored(project.path());
        let missing: Vec<_> = files.iter().filter(|file| !back.contains(file)).collect();
        let extra: Vec<_> = back.iter().filter(|file| !files.contains(file)).collect();
        assert_eq!((missing, extra), (vec![], vec![]), "every byte comes back");
        assert_eq!(written(), Some(done_at), "with the time it was written");
        let early = ChangeState::at(&run).written_at(StateRecord::Done("2"));
        assert_eq!(early, Some(before_1970), "even one before 1970");
        assert!(!project.path().join("openspec/.run").exists());
        let on_database = project.db_path("database");
        build_read_model(project.path(), &on_database).expect("build from the database");
        assert_eq!(all_rows(&on_database), all_rows(&on_files));

        let index = Connection::open(&on_database).expect("open the read model");
        index
            .execute("UPDATE changes SET title = 'old'", [])
            .expect("write over every title");
        drop(index);
        ChangeState::at(&project.path().join("openspec/changes/archive/001-run"))
            .append_event(EventStream::Change, &event("later"))
            .expect("append an event");
        build_read_model(project.path(), &on_database).expect("update from the database");
        let fresh: Vec<String> = texts(&on_database)
            .0
            .into_iter()
            .filter(|(_, title)| title.as_deref() != Some("old"))
            .map(|(folder, _)| folder)
            .collect();
        assert_eq!(
            fresh,
            ["001-run"],
            "only the change with a new event is read"
        );
    });
}

/// One write of a random history, by the number of its record and its text.
#[derive(Clone, Debug)]
enum Step {
    /// Writes a record.
    Write(usize, u8),
    /// Writes a record with its event.
    WithEvent(usize, u8),
    /// Appends an event.
    Append(bool, u8),
    /// Removes a record.
    Remove(usize),
    /// Keeps two records as those of an attempt.
    Keep(usize, u64),
    /// Copies a record and the change's events, writes, and puts them back.
    PutBack(usize),
    /// Holds a task and lets go of it.
    Hold,
    /// Moves a cursor.
    Cursor(u64),
    /// Makes the change a draft again.
    Draft,
}

/// The records a random history writes.
const RECORDS: [StateRecord<'static>; 6] = [
    StateRecord::Approval,
    StateRecord::Done("1"),
    StateRecord::Dead("1"),
    StateRecord::DeadPatch("1"),
    StateRecord::Regressed("change"),
    StateRecord::Result("1"),
];

/// Any step.
fn step() -> impl Strategy<Value = Step> {
    let record = 0..RECORDS.len();
    prop_oneof![
        (record.clone(), any::<u8>()).prop_map(|(record, text)| Step::Write(record, text)),
        (record.clone(), any::<u8>()).prop_map(|(record, text)| Step::WithEvent(record, text)),
        (any::<bool>(), any::<u8>()).prop_map(|(change, text)| Step::Append(change, text)),
        record.clone().prop_map(Step::Remove),
        (record.clone(), 1..4_u64).prop_map(|(record, attempt)| Step::Keep(record, attempt)),
        record.prop_map(Step::PutBack),
        Just(Step::Hold),
        any::<u64>().prop_map(Step::Cursor),
        Just(Step::Draft),
    ]
}

/// The stream of a task or of the change.
fn stream(change: bool) -> EventStream<'static> {
    if change {
        EventStream::Change
    } else {
        EventStream::Task("1")
    }
}

/// Takes one step and gives what its caller is told, errors by their kind.
fn take(state: &ChangeState, step: &Step) -> String {
    let kind = |result: std::io::Result<()>| format!("{:?}", result.map_err(|error| error.kind()));
    match step {
        Step::Write(record, text) => kind(state.write(RECORDS[*record], &format!("{text}\nx"))),
        Step::WithEvent(record, text) => kind(state.write_with_event(
            RECORDS[*record],
            &text.to_string(),
            stream(record % 2 == 0),
            &event(&text.to_string()),
        )),
        Step::Append(change, text) => {
            kind(state.append_event(stream(*change), &event(&text.to_string())))
        }
        Step::Remove(record) => kind(state.remove(RECORDS[*record])),
        Step::Keep(record, attempt) => format!(
            "{:?}",
            state
                .keep(
                    &[RECORDS[*record], StateRecord::Result("1")],
                    *attempt,
                    EventStream::Change,
                    &event("kept"),
                )
                .map_err(|error| error.kind())
        ),
        Step::PutBack(record) => {
            let copy = state.copy(&[RECORDS[*record]], &[EventStream::Change]);
            let _ = state.write(RECORDS[*record], "other");
            let _ = state.append_event(EventStream::Change, &event("other"));
            state.put_back(&copy);
            String::new()
        }
        Step::Hold => {
            let held = format!("{:?}", state.hold_task("1", 5));
            let again = format!("{:?}", state.hold_task("1", 6));
            let holder = format!("{:?} {:?}", state.task_holder("1"), state.running_tasks());
            state.release_task("1");
            format!("{held} {again} {holder}")
        }
        Step::Cursor(position) => {
            let mut cursor = state.read_cursor("watch").expect("read the cursor");
            cursor.move_to("change.jsonl", *position);
            kind(state.write_cursor("watch", &cursor))
        }
        Step::Draft => kind(state.reset_to_draft()),
    }
}

/// Everything a reader can see of a change.
fn seen(state: &ChangeState) -> String {
    let records: Vec<_> = RECORDS
        .iter()
        .map(|record| {
            (
                state.has(*record),
                state.read(*record),
                state.last_kept(*record),
                state.written_at(*record).is_some(),
            )
        })
        .collect();
    let streams: Vec<_> = state
        .event_file_names()
        .iter()
        .map(|name| {
            let mut file = state.open_event_file(name).expect("open the stream");
            let half = file.size() / 2;
            (
                name.clone(),
                file.size(),
                file.starts_line(half).expect("look at the stream"),
                file.read_from(half).expect("read the second half"),
                file.read_from(file.size() + 1).is_err(),
            )
        })
        .collect();
    format!(
        "{records:?} {streams:?} {:?} {:?} {} {:?}",
        state.event_streams(),
        state.done_tasks(),
        state.has_halt(),
        state.read_cursor("watch"),
    )
}

/// Proves the same writes give the same state on files and on a database.
///
/// Covers: rust-storage/the-same-writes-on-both
#[test]
fn same_writes_on_both() {
    at_home("same_writes_on_both", |home| {
        let on_files = project(home, "files", None);
        let on_database = project(home, "database", Some("both"));
        let cases = Cell::new(1);
        let config = ProptestConfig {
            cases: 40,
            failure_persistence: None,
            ..ProptestConfig::default()
        };
        proptest!(config, |(steps in proptest::collection::vec(step(), 1..14))| {
            cases.set(cases.get() + 1);
            let change = format!("openspec/changes/{:03}-case", cases.get());
            fs::create_dir_all(on_files.join(&change))?;
            fs::create_dir_all(on_database.join(&change))?;
            let files = ChangeState::at(&on_files.join(&change));
            let database = ChangeState::at(&on_database.join(&change));
            for step in &steps {
                prop_assert_eq!(take(&database, step), take(&files, step), "{:?}", step);
                prop_assert_eq!(seen(&database), seen(&files), "after {:?}", step);
            }
            prop_assert_eq!(
                stored_change_files(&on_database.join(&change)),
                stored_change_files(&on_files.join(&change))
            );
            prop_assert!(!on_database.join(&change).join(".run").exists());
        });
    });
}

/// Proves a record is not kept when its event cannot be written.
///
/// Covers: rust-storage/a-record-without-its-event
#[test]
fn record_and_event_together() {
    at_home("record_and_event_together", |home| {
        let root = project(home, "together", Some("together"));
        let state = ChangeState::at(&root.join(CHANGE));
        state
            .write(StateRecord::Dead("1"), "why")
            .expect("write a record");
        Connection::open(database_file(home, "together"))
            .expect("open the database")
            .execute_batch(
                "CREATE TRIGGER no_events BEFORE INSERT ON events
                 BEGIN SELECT raise(ABORT, 'no events today'); END;",
            )
            .expect("refuse every event");
        let done = StateRecord::Done("1");
        let error = state
            .write_with_event(done, "x", EventStream::Task("1"), &event("done"))
            .expect_err("the event is refused");
        assert!(error.to_string().contains("no events today"), "{error}");
        assert!(!state.has(done), "the record is not kept either");
        let kept = state.keep(
            &[StateRecord::Dead("1")],
            1,
            EventStream::Task("1"),
            &event("retry"),
        );
        assert!(kept.is_err());
        assert_eq!(state.read(StateRecord::Dead("1")).as_deref(), Some("why"));
        assert_eq!(state.last_kept(StateRecord::Dead("1")), 0);
    });
}

/// Proves a database that cannot be used is an error, never an empty project.
///
/// Covers: rust-storage/a-database-that-cannot-be-used
#[test]
fn unusable_database() {
    at_home("unusable_database", |home| {
        let root = project(home, "unusable", Some("unusable"));
        check_state(&root).expect("a good database");
        check_state(&home.join("nowhere")).expect("a folder without osq.toml");

        fs::write(root.join("osq.toml"), "[state]\ndatabase = \"gone\"\n").expect("name another");
        let file = database_file(home, "gone");
        assert_eq!(
            check_state(&root)
                .expect_err("no such database")
                .to_string(),
            format!(
                "this project's database is missing: {}\nBackups are in {}, or in the state.backupDir of osq.toml. To go back to one, stop osq, remove osq.db-wal and osq.db-shm, and copy the backup to osq.db.",
                file.display(),
                file.with_file_name("backups").display()
            )
        );
        assert!(!file.exists(), "and none is made");
        let state = ChangeState::at(&root.join(CHANGE));
        assert!(state.write(StateRecord::Approval, "x").is_err());
        assert!(stored_change_files(&root.join(CHANGE)).is_err());

        fs::create_dir_all(file.parent().expect("a folder")).expect("create the folder");
        Connection::open(&file)
            .expect("create a database")
            .execute_batch("PRAGMA user_version = 2;")
            .expect("give it a later version");
        assert_eq!(
            check_state(&root).expect_err("a later version").to_string(),
            format!(
                "{} has tables of version 2, and this osq reads version 1.\nUse the osq that wrote it.",
                file.display()
            )
        );

        fs::write(root.join("osq.toml"), "[state]\ndatabase = \"").expect("write half a file");
        assert!(state.write(StateRecord::Approval, "x").is_err());
        assert!(!root.join(CHANGE).join(".run").exists(), "no file is made");
        fs::remove_file(root.join("osq.toml")).expect("remove the setting");
        fs::create_dir(root.join("osq.toml")).expect("a setting that cannot be read");
        assert!(state.write(StateRecord::Approval, "x").is_err());
        fs::remove_dir(root.join("osq.toml")).expect("remove it again");
        fs::write(root.join("osq.toml"), "title = \"").expect("write half a file");
        state
            .write(StateRecord::Approval, "x")
            .expect("a project of files goes on");
    });
}

/// Proves a git worktree keeps its state where its checkout does.
///
/// Covers: rust-storage/a-worktree-of-the-project
#[test]
fn worktree_follows_checkout() {
    at_home("worktree_follows_checkout", |home| {
        let root = project(home, "checkout", Some("checkout"));
        let worktree = project(home, "worktree", None);
        let state = ChangeState::at(&root.join(CHANGE));
        state
            .write(StateRecord::Base, "tip")
            .expect("write a record");
        let seen = || ChangeState::at(&worktree.join(CHANGE)).read(StateRecord::Base);
        assert_eq!(seen(), None, "a folder of its own has its own state");
        fs::write(worktree.join("osq.toml"), "[state]\ndatabase = \"older\"\n")
            .expect("write an older setting");
        let git = format!("gitdir: {}/.git/worktrees/one\n", root.display());
        fs::write(worktree.join(".git"), git).expect("make it a worktree");
        assert_eq!(seen().as_deref(), Some("tip"));
        fs::write(worktree.join(".git"), "gitdir: elsewhere\n").expect("make it a submodule");
        fs::remove_file(worktree.join("osq.toml")).expect("remove the setting");
        assert_eq!(seen(), None);
    });
}

/// Proves an agent's result file is taken in, and not again once kept.
///
/// Covers: rust-storage/a-result-an-agent-writes
#[test]
fn agent_results() {
    at_home("agent_results", |home| {
        let root = project(home, "results", Some("results"));
        let state = ChangeState::at(&root.join(CHANGE));
        let result = StateRecord::Result("1");
        let file = root.join(CHANGE).join(".run/results/1.md");
        fs::create_dir_all(file.parent().expect("a folder")).expect("create the folder");
        fs::write(&file, "first").expect("write as the agent");
        assert_eq!(state.read(result).as_deref(), Some("first"));
        let last_write = || {
            Connection::open(database_file(home, "results"))
                .and_then(|open| {
                    open.query_row("SELECT max(id) FROM records", [], |row| {
                        row.get::<_, i64>(0)
                    })
                })
                .expect("read the last write")
        };
        let taken = last_write();
        assert_eq!(state.read(result).as_deref(), Some("first"));
        assert_eq!(last_write(), taken, "it is taken in once");
        fs::write(&file, "second").expect("write as the agent");
        fs::File::options()
            .write(true)
            .open(&file)
            .and_then(|file| file.set_modified(SystemTime::now() + Duration::from_secs(5)))
            .expect("write it later");
        assert_eq!(state.read(result).as_deref(), Some("second"));
        state
            .keep(&[result], 1, EventStream::Task("1"), &event("retry"))
            .expect("keep the result");
        assert_eq!(state.read(result), None, "it is not taken in again");
        assert_eq!(state.last_kept(result), 1);
        fs::write(&file, "third").expect("write as the agent");
        state.remove(result).expect("remove the result");
        assert_eq!(state.read(result), None);
    });
}

/// Proves git is told to pass over the whole folder of a database's change.
///
/// Covers: rust-storage/the-lock-s-ignore-file
#[test]
fn lock_ignore_file() {
    at_home("lock_ignore_file", |home| {
        for (id, expected) in [(Some("lock"), true), (None, false)] {
            let root = project(home, "lock", id);
            let change = root.join(CHANGE);
            drop(ChangeState::at(&change).open_lock().expect("take the lock"));
            let rules = fs::read_to_string(change.join(".run/.gitignore")).expect("the rules");
            assert_eq!(rules == "*\n", expected, "{rules}");
        }
    });
}

/// Proves which writes touch the file that wakes a watcher.
///
/// Covers: rust-storage/writes-that-wake
#[test]
fn writes_that_wake() {
    at_home("writes_that_wake", |home| {
        let root = project(home, "wake", Some("wake"));
        let folder = state_wake_folder(&root).expect("a folder to watch");
        assert!(folder.is_dir());
        assert_eq!(state_wake_folder(&project(home, "files", None)), None);
        let state = ChangeState::at(&root.join(CHANGE));
        let woken = || {
            let file = folder.join("001-one");
            let there = file.exists();
            let _ = fs::remove_file(file);
            there
        };
        assert!(!woken());
        state
            .write(StateRecord::Dead("1"), "x")
            .expect("write a record");
        assert!(woken(), "a write");
        state
            .write_with_event(
                StateRecord::Done("1"),
                "x",
                EventStream::Change,
                &event("x"),
            )
            .expect("write a record with its event");
        assert!(woken(), "a record with its event");
        state
            .append_event(EventStream::Change, &event("x"))
            .expect("append an event");
        assert!(woken(), "an event");
        state.remove(StateRecord::Done("1")).expect("remove");
        assert!(woken(), "a removal");
        state
            .keep(
                &[StateRecord::Dead("1")],
                1,
                EventStream::Change,
                &event("x"),
            )
            .expect("keep");
        assert!(woken(), "a kept record");
        state.hold_task("1", 1).expect("hold a task");
        assert!(woken(), "a held task");
        let cursor = state.read_cursor("watch").expect("read a cursor");
        state.write_cursor("watch", &cursor).expect("move a cursor");
        assert!(!woken(), "a cursor wakes nobody");
        assert!(state.read(StateRecord::Approval).is_none());
        assert!(!woken(), "a read wakes nobody");
    });
}
