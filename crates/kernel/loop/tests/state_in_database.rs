//! Proves the loop with a project whose state is in a database.

mod delivery_support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, SystemTime};

use delivery_support::{Call, TestFeature, active_change, rejected, scratch, write_events};
use osq_core::{
    Access, Call as OperationCall, EventKind, Feature, FeatureError, Invocation, Operation, Output,
    Reply,
};
use osq_kernel_config::Config;
use osq_kernel_loop::{ChangeNews, NewsTiming, Wake, Woke, run_command, run_operation};
use osq_kernel_storage::{ChangeState, StateRecord, day_of, import_state, write_queue_approval};

/// The change every test writes to.
const CHANGE: &str = "007-seven";

/// Runs `body` in a process of its own whose home folder is new and empty,
/// because a project's database lies under the home folder.
fn at_home(test: &str, body: impl FnOnce(&Path)) {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("state_in_database")
        .join(test);
    if std::env::var_os("HOME").as_deref() == Some(home.as_os_str()) {
        return body(&home);
    }
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).expect("create the home folder");
    let run = Command::new(std::env::current_exe().expect("the test binary has a path"))
        .args(["--exact", test, "--nocapture"])
        .env("HOME", &home)
        .output()
        .expect("run the test in its own home");
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

/// A project with one change that was rejected, its state in a database.
fn project(home: &Path, test: &str) -> (PathBuf, ChangeState) {
    let root = scratch("state_in_database", test);
    let change = active_change(&root, CHANGE);
    write_events(&change, "change.jsonl", &[rejected("no")]);
    let id = test.replace('_', "-");
    let file = home.join(".osq/projects").join(&id).join("osq.db");
    import_state(&root, &file).expect("import the state");
    fs::remove_dir_all(change.join(".run")).expect("remove the state files");
    fs::write(
        root.join("osq.toml"),
        format!("[state]\ndatabase = \"{id}\"\n"),
    )
    .expect("name the database");
    (root, ChangeState::at(&change))
}

/// A feature with one command that reacts to a rejection.
fn seen() -> TestFeature {
    TestFeature::new("seen")
        .command("noop", "writes nothing", "")
        .result("noop", Ok(Output::text("ran")))
        .kinds(&[EventKind::Rejected])
}

/// A feature with one operation that a plan may call.
struct Planning;

impl Feature for Planning {
    fn name(&self) -> &'static str {
        "planning"
    }

    fn commands(&self) -> Vec<osq_core::Command> {
        Vec::new()
    }

    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }

    fn operations(&self) -> Vec<Operation> {
        vec![Operation::new("draft", "drafts").with_access(Access::Plan)]
    }

    fn call(&self, _call: &OperationCall) -> Result<Reply, FeatureError> {
        Ok(Reply::json(serde_json::json!({})))
    }
}

/// Proves nothing runs when the project's database is missing.
///
/// Covers: rust-loop/a-project-whose-database-is-missing
#[test]
fn missing_database_runs_nothing() {
    at_home("missing_database_runs_nothing", |home| {
        let (root, _) = project(home, "missing_database_runs_nothing");
        let call = OperationCall::new(&root, "draft", serde_json::json!({}));
        let invocation = Invocation::new(&root, "noop", Vec::new());

        let feature = seen();
        let reader = feature.clone();
        let features: Vec<Box<dyn Feature>> = vec![Box::new(feature), Box::new(Planning)];
        let ran = run_command(&features, &invocation);
        assert!(ran.result.is_ok() && ran.failures.is_empty(), "{ran:?}");
        let reacted = |calls: &[Call]| {
            calls
                .iter()
                .filter(|call| matches!(call, Call::React { .. }))
                .count()
        };
        assert_eq!(reacted(&reader.recorded()), 1, "the event is delivered");
        assert!(run_operation(&features, &call).result.is_ok());

        fs::write(root.join("osq.toml"), "[state]\ndatabase = \"gone\"\n").expect("name another");
        let before = reader.recorded().len();
        let command = run_command(&features, &invocation);
        let message = command.result.expect_err("no database").to_string();
        assert!(
            message.contains("this project's database is missing"),
            "{message}"
        );
        assert_eq!((command.failures.len(), command.warnings.len()), (0, 0));
        let operation = run_operation(&features, &call);
        assert_eq!(
            operation.result.expect_err("no database").to_string(),
            message.replace("noop", "draft")
        );
        assert_eq!((operation.failures.len(), operation.warnings.len()), (0, 0));
        assert_eq!(reader.recorded().len(), before, "no feature is called");
    });
}

/// Proves a write to the database wakes the loop, and a cursor does not.
///
/// Covers: rust-loop/a-database-write-wakes-the-loop
#[test]
fn database_write_wakes() {
    at_home("database_write_wakes", |home| {
        let (root, state) = project(home, "database_write_wakes");
        let mut wake = Wake::watching(&root).expect("watch the project");
        let cursor = state.read_cursor("watch").expect("read a cursor");
        state.write_cursor("watch", &cursor).expect("move a cursor");
        assert_eq!(wake.wait(Duration::from_millis(300)), Woke::Timeout);
        state.write(StateRecord::Approval, "x").expect("approve");
        assert_eq!(wake.wait(Duration::from_secs(10)), Woke::Signal);
    });
}

/// Gives the items of `news` on a channel, so that a missing one ends a test.
fn listen(news: ChangeNews) -> mpsc::Receiver<Vec<u64>> {
    let (sender, items) = mpsc::channel();
    thread::spawn(move || {
        for item in news {
            if sender.send(item).is_err() {
                break;
            }
        }
    });
    items
}

/// Proves a write to the database is news of its change.
///
/// Covers: rust-loop/news-of-a-database-write
#[test]
fn database_write_is_news() {
    at_home("database_write_is_news", |home| {
        let (root, state) = project(home, "database_write_is_news");
        let timing = NewsTiming {
            gather: Duration::from_millis(100),
            poll: Duration::from_secs(60),
        };
        let news =
            ChangeNews::open(&root, home, &Config::default(), timing).expect("watch the project");
        let items = listen(news);
        let next = || items.recv_timeout(Duration::from_secs(10));
        state.write(StateRecord::Approval, "x").expect("approve");
        assert_eq!(next(), Ok(vec![7]), "a change's record");
        write_queue_approval(&root, &[], "me", "2026-12-31").expect("approve the queue");
        assert_eq!(next(), Ok(Vec::new()), "a record of the project");
    });
}

/// Proves news follows a project whose state moves into a database.
///
/// Covers: rust-loop/news-after-a-move
#[test]
fn news_after_a_move() {
    at_home("news_after_a_move", |home| {
        let (root, state) = project(home, "news_after_a_move");
        let setting = fs::read(root.join("osq.toml")).expect("read the setting");
        fs::remove_file(root.join("osq.toml")).expect("a project of files");
        let timing = NewsTiming {
            gather: Duration::from_millis(100),
            poll: Duration::from_millis(200),
        };
        let news =
            ChangeNews::open(&root, home, &Config::default(), timing).expect("watch the project");
        let items = listen(news);
        fs::write(root.join("osq.toml"), setting).expect("name the database");
        let next = || items.recv_timeout(Duration::from_secs(10));
        assert_eq!(next(), Ok(Vec::new()), "the state moved");
        state.write(StateRecord::Approval, "x").expect("approve");
        assert_eq!(next(), Ok(vec![7]), "a write to the database");
    });
}

/// Proves a command that writes makes the backup of its day, and one that only
/// reads does not.
///
/// Covers: rust-loop/a-backup-after-a-command
#[test]
fn backup_after_a_command() {
    at_home("backup_after_a_command", |home| {
        let (root, _) = project(home, "backup_after_a_command");
        let features: Vec<Box<dyn Feature>> = vec![Box::new(seen())];
        let invocation = Invocation::new(&root, "noop", Vec::new());
        let setting = fs::read_to_string(root.join("osq.toml")).expect("read the setting");
        fs::write(
            root.join("osq.toml"),
            format!("{setting}keepBackups = 1\nbackupDir = \"~/kept\"\n"),
        )
        .expect("name a folder");
        let folder = home.join("kept/backup-after-a-command");
        fs::create_dir_all(&folder).expect("create the folder");
        fs::write(folder.join("2026-01-01.db"), "old").expect("write an old backup");
        let day = day_of(SystemTime::now());
        let ran = run_command(&features, &invocation);
        let warnings: Vec<String> = Vec::new();
        assert_eq!(ran.warnings, warnings);
        let backup = folder.join(format!("{day}.db"));
        assert!(backup.is_file(), "a backup of the day");
        assert!(!folder.join("2026-01-01.db").exists(), "one is kept");

        fs::remove_file(&backup).expect("remove the backup");
        assert_eq!(run_command(&features, &invocation).warnings, warnings);
        assert!(!backup.exists(), "one look a day");
    });
}

/// Proves a backup that fails is a warning, and the command still works.
///
/// Covers: rust-loop/a-backup-that-fails
#[test]
fn backup_that_fails() {
    at_home("backup_that_fails", |home| {
        let (root, _) = project(home, "backup_that_fails");
        fs::write(home.join(".osq/projects/backup-that-fails/backups"), "")
            .expect("write a file in the way");
        let features: Vec<Box<dyn Feature>> = vec![Box::new(seen()), Box::new(Planning)];
        let call = OperationCall::new(&root, "draft", serde_json::json!({}));
        let ran = run_operation(&features, &call);
        assert!(ran.result.is_ok());
        assert_eq!(ran.warnings.len(), 1, "{:?}", ran.warnings);
        assert!(
            ran.warnings[0].starts_with("today's backup of the database failed: "),
            "{}",
            ran.warnings[0]
        );
        let printed = run_command(&features, &Invocation::new(&root, "noop", Vec::new()));
        assert!(printed.warnings.is_empty(), "one warning a day");
    });
}
