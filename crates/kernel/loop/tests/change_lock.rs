//! Proves the change lock's holder record, its waits, skips and refusals.

mod delivery_support;

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use delivery_support::{TestFeature, active_change, rejected, scratch, write_events};
use osq_core::{EventKind, Feature, Invocation, Output};
use osq_kernel_config::Timeouts;
use osq_kernel_loop::{
    ChangeLockError, HolderKind, LockHolder, LockOutcome, WhenBusy, run_command, take_change_lock,
};

/// A fresh change folder under `CARGO_TARGET_TMPDIR`, named after its test and row.
fn change_folder(test: &str, row: &str, folder: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("change_lock_tests")
        .join(test)
        .join(row);
    let _ = fs::remove_dir_all(&root);
    let change = root.join("openspec").join("changes").join(folder);
    fs::create_dir_all(&change).expect("the change folder is created");
    change
}

/// One change's lock file path.
fn lock_path(change: &Path) -> PathBuf {
    change.join(".run").join("delivery.lock")
}

/// Writes one lock file text, creating its `.run` folder.
fn write_lock(change: &Path, text: &str) {
    let path = lock_path(change);
    fs::create_dir_all(path.parent().expect("the lock file has a folder"))
        .expect("the run folder is created");
    fs::write(path, text).expect("the lock file is written");
}

/// Holds one change's lock through a `File` of this test, with a record text.
fn held_lock(change: &Path, text: &str) -> File {
    write_lock(change, text);
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path(change))
        .expect("the lock file is opened");
    file.lock().expect("the test holds the lock");
    file
}

/// The record text of a task, verify or command holder.
fn record(holder: &LockHolder) -> String {
    let kind = match holder.kind {
        HolderKind::Task => "task",
        HolderKind::Verify => "verify",
        HolderKind::Command => "command",
    };
    format!(
        "{{\"kind\":\"{kind}\",\"pid\":{},\"since\":{}}}\n",
        holder.pid, holder.since
    )
}

/// Asserts a waiting error names no holder and no age.
fn expect_no_holder(error: &ChangeLockError) {
    assert_eq!(
        *error,
        ChangeLockError::Busy {
            change: "001-a".to_owned(),
            holder: None,
            age: None,
        }
    );
}

/// Asserts a waiting error names one holder and its age.
fn expect_holder(error: &ChangeLockError, holder: LockHolder, age: u64) {
    assert_eq!(
        *error,
        ChangeLockError::Busy {
            change: "001-a".to_owned(),
            holder: Some(holder),
            age: Some(Duration::from_secs(age)),
        }
    );
}

/// Asserts an outcome is a refused lock with this holder and age.
fn expect_busy(outcome: Result<LockOutcome, ChangeLockError>, holder: LockHolder, age: u64) {
    match outcome {
        Err(error) => expect_holder(&error, holder, age),
        other => panic!("expected Busy, got {other:?}"),
    }
}

/// Asserts an outcome holds the lock and returns the guard.
fn expect_held(outcome: Result<LockOutcome, ChangeLockError>) -> osq_kernel_loop::ChangeLock {
    match outcome {
        Ok(LockOutcome::Held(lock)) => lock,
        other => panic!("expected Held, got {other:?}"),
    }
}

/// Proves a free lock is taken both with `Skip` and with `Wait`.
///
/// Covers: rust-loop/free-lock
#[test]
fn free_lock() {
    let change = change_folder("free_lock", "free-lock", "001-a");
    assert!(!change.join(".run").exists());
    let holder = LockHolder::new(HolderKind::Task, 4242, 1000);

    let lock = expect_held(take_change_lock(&change, "001-a", &holder, WhenBusy::Skip));
    assert_eq!(
        fs::read_to_string(lock_path(&change)).expect("the record reads"),
        record(&holder)
    );
    drop(lock);

    let waiting = WhenBusy::Wait {
        wait: Duration::from_secs(5),
        retry: Duration::from_millis(50),
    };
    let _lock = expect_held(take_change_lock(&change, "001-a", &holder, waiting));
    assert_eq!(
        fs::read_to_string(lock_path(&change)).expect("the record reads"),
        record(&holder)
    );
}

/// Proves every row of the holder-kind table.
///
/// Covers: rust-loop/holder-kinds
#[test]
fn holder_kinds() {
    let wait = WhenBusy::Wait {
        wait: Duration::from_secs(2),
        retry: Duration::from_millis(50),
    };
    let asker = LockHolder::new(HolderKind::Command, 7, 1200);
    let task = LockHolder::new(HolderKind::Task, 4242, 475);
    let verify = LockHolder::new(HolderKind::Verify, 4243, 1170);
    let command = LockHolder::new(HolderKind::Command, 4244, 1195);

    skip_task("001-a", &task, &asker, WhenBusy::Skip);
    wait_task("001-a", &task, &asker, wait);
    wait_verify("001-a", &verify, &asker, wait);
    wait_command("001-a", &command, &asker, wait, 2);
    wait_empty("001-a", &asker, wait, 2);
    wait_later_holder("001-a", &asker, wait);
}

/// Proves `Skip` leaves at once for a task record.
fn skip_task(row: &str, holder: &LockHolder, asker: &LockHolder, when_busy: WhenBusy) {
    let change = change_folder("holder_kinds", row, "001-a");
    let _held = held_lock(&change, &record(holder));
    let start = Instant::now();
    let outcome = take_change_lock(&change, "001-a", asker, when_busy).expect("a skip is no error");
    assert!(start.elapsed() < Duration::from_secs(1));
    assert!(matches!(outcome, LockOutcome::Skipped));
}

/// Proves `Wait` refuses a task record at once with its holder and age.
fn wait_task(row: &str, holder: &LockHolder, asker: &LockHolder, when_busy: WhenBusy) {
    let change = change_folder("holder_kinds", row, "001-a");
    let _held = held_lock(&change, &record(holder));
    let start = Instant::now();
    let outcome = take_change_lock(&change, "001-a", asker, when_busy);
    assert!(start.elapsed() < Duration::from_secs(1));
    expect_busy(outcome, *holder, 725);
}

/// Proves `Wait` refuses a verify record at once with its holder and age.
fn wait_verify(row: &str, holder: &LockHolder, asker: &LockHolder, when_busy: WhenBusy) {
    let change = change_folder("holder_kinds", row, "001-a");
    let _held = held_lock(&change, &record(holder));
    let start = Instant::now();
    let outcome = take_change_lock(&change, "001-a", asker, when_busy);
    assert!(start.elapsed() < Duration::from_secs(1));
    expect_busy(outcome, *holder, 30);
}

/// Proves `Wait` retries a command record until the wait passes, then refuses.
fn wait_command(
    row: &str,
    holder: &LockHolder,
    asker: &LockHolder,
    when_busy: WhenBusy,
    wait: u64,
) {
    let change = change_folder("holder_kinds", row, "001-a");
    let _held = held_lock(&change, &record(holder));
    let start = Instant::now();
    let outcome = take_change_lock(&change, "001-a", asker, when_busy);
    assert!(start.elapsed() >= Duration::from_secs(wait));
    expect_busy(outcome, *holder, 5);
}

/// Proves `Wait` retries an empty record until the wait passes, then refuses.
fn wait_empty(row: &str, asker: &LockHolder, when_busy: WhenBusy, wait: u64) {
    let change = change_folder("holder_kinds", row, "001-a");
    let _held = held_lock(&change, "");
    let start = Instant::now();
    let outcome = take_change_lock(&change, "001-a", asker, when_busy);
    assert!(start.elapsed() >= Duration::from_secs(wait));
    match outcome {
        Err(error) => expect_no_holder(&error),
        other => panic!("expected Busy, got {other:?}"),
    }
}

/// Proves an age is zero when the holder's start is later than the asker's.
fn wait_later_holder(row: &str, asker: &LockHolder, when_busy: WhenBusy) {
    let change = change_folder("holder_kinds", row, "001-a");
    let later = LockHolder::new(HolderKind::Task, 4242, asker.since + 100);
    let _held = held_lock(&change, &record(&later));
    let outcome = take_change_lock(&change, "001-a", asker, when_busy);
    match outcome {
        Err(error) => expect_holder(&error, later, 0),
        other => panic!("expected Busy, got {other:?}"),
    }
}

/// Proves delivery reports a lock IO error with the unchanged delivery text.
///
/// Covers: rust-loop/lock-error
#[test]
fn delivery_io_message() {
    let root = scratch("change_lock", "delivery-io-message");
    let change = active_change(&root, "001-a");
    write_events(&change, "change.jsonl", &[rejected("1")]);
    fs::create_dir_all(lock_path(&change)).expect("the lock path is a folder");
    let error = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path(&change))
        .expect_err("a folder is not a lock file");
    let feature = TestFeature::new("seen")
        .command("noop", "writes nothing", "")
        .result("noop", Ok(Output::text("")))
        .kinds(&[EventKind::Rejected]);
    let features: Vec<Box<dyn Feature>> = vec![Box::new(feature)];

    let run = run_command(&features, &Invocation::new(&root, "noop", Vec::new()));
    assert_eq!(run.failures.len(), 1);
    assert_eq!(run.failures[0].feature, "delivery");
    assert_eq!(
        run.failures[0].message,
        format!("delivery lock of 001-a could not be taken: {error}")
    );
}

/// Proves every row of the holder-record table.
///
/// Covers: rust-loop/holder-records
#[test]
fn holder_records() {
    let when_busy = WhenBusy::Wait {
        wait: Duration::from_millis(100),
        retry: Duration::from_millis(50),
    };
    let asker = LockHolder::new(HolderKind::Command, 7, 1200);
    let rows = [
        (
            "verify",
            "{\"kind\":\"verify\",\"pid\":12,\"since\":1100}\n",
            Some(LockHolder::new(HolderKind::Verify, 12, 1100)),
        ),
        (
            "command",
            "{\"kind\":\"command\",\"pid\":13,\"since\":1150}",
            Some(LockHolder::new(HolderKind::Command, 13, 1150)),
        ),
        (
            "agent",
            "{\"kind\":\"agent\",\"pid\":12,\"since\":1100}\n",
            None,
        ),
        (
            "negative",
            "{\"kind\":\"task\",\"pid\":-1,\"since\":1100}\n",
            None,
        ),
        (
            "missing-since",
            "{\"kind\":\"task\",\"since\":1100}\n",
            None,
        ),
        ("not-json", "not json", None),
    ];
    for (row, text, expected) in rows {
        let change = change_folder("holder_records", row, "001-a");
        let _held = held_lock(&change, text);
        let outcome = take_change_lock(&change, "001-a", &asker, when_busy);
        match (outcome, expected) {
            (Err(error), Some(holder)) => {
                expect_holder(&error, holder, asker.since.saturating_sub(holder.since));
            }
            (Err(error), None) => expect_no_holder(&error),
            (other, _) => panic!("expected Busy for {row}, got {other:?}"),
        }
    }
}

/// Proves a waiting command takes the lock once its holder drops it.
///
/// Covers: rust-loop/wait-ends-when-the-lock-is-freed
#[test]
fn wait_ends_when_the_lock_is_freed() {
    let change = change_folder("wait_ends", "wait-ends", "001-a");
    let command = LockHolder::new(HolderKind::Command, 4244, 1195);
    let held = held_lock(&change, &record(&command));
    let path = lock_path(&change);
    let dropper = thread::spawn(move || {
        thread::sleep(Duration::from_millis(200));
        drop(held);
    });
    let holder = LockHolder::new(HolderKind::Command, 7, 1200);
    let when_busy = WhenBusy::Wait {
        wait: Duration::from_secs(5),
        retry: Duration::from_millis(50),
    };

    let start = Instant::now();
    let lock = expect_held(take_change_lock(&change, "001-a", &holder, when_busy));
    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(
        fs::read_to_string(path).expect("the record reads"),
        record(&holder)
    );
    drop(lock);
    dropper.join().expect("the dropper ends");
}

/// Proves a waiting command sleeps its retry interval before looking again.
#[test]
fn retry_interval_is_honoured() {
    let change = change_folder("retry_interval", "retry-interval", "001-a");
    let command = LockHolder::new(HolderKind::Command, 4244, 1195);
    let held = held_lock(&change, &record(&command));
    let dropper = thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        drop(held);
    });
    let holder = LockHolder::new(HolderKind::Command, 7, 1200);
    let when_busy = WhenBusy::Wait {
        wait: Duration::from_secs(5),
        retry: Duration::from_millis(400),
    };

    let start = Instant::now();
    let lock = expect_held(take_change_lock(&change, "001-a", &holder, when_busy));
    assert!(start.elapsed() >= Duration::from_millis(300));
    drop(lock);
    dropper.join().expect("the dropper ends");
}

/// Proves a stale record without a lock never blocks the next holder.
///
/// Covers: rust-loop/stale-record-without-a-lock
#[test]
fn stale_record_without_a_lock() {
    let change = change_folder("stale_record", "stale-record", "001-a");
    let stale = LockHolder::new(HolderKind::Task, 4242, 475);
    write_lock(&change, &record(&stale));
    let holder = LockHolder::new(HolderKind::Command, 7, 1200);
    let when_busy = WhenBusy::Wait {
        wait: Duration::from_secs(5),
        retry: Duration::from_millis(50),
    };

    let start = Instant::now();
    let lock = expect_held(take_change_lock(&change, "001-a", &holder, when_busy));
    assert!(start.elapsed() < Duration::from_secs(1));
    assert_eq!(
        fs::read_to_string(lock_path(&change)).expect("the record reads"),
        record(&holder)
    );
    drop(lock);
}

/// Proves an IO error on the lock file is reported for either mode.
///
/// Covers: rust-loop/change-lock-io-error
#[test]
fn change_lock_io_error() {
    let change = change_folder("io_error", "io-error", "001-a");
    fs::create_dir_all(lock_path(&change)).expect("the lock path is a folder");
    let holder = LockHolder::new(HolderKind::Task, 4242, 1000);
    let wait = WhenBusy::Wait {
        wait: Duration::from_secs(1),
        retry: Duration::from_millis(50),
    };

    for when_busy in [WhenBusy::Skip, wait] {
        let error = take_change_lock(&change, "001-a", &holder, when_busy)
            .expect_err("a folder is not a lock file");
        match error {
            ChangeLockError::Io { change, message } => {
                assert_eq!(change, "001-a");
                assert_ne!(message, "");
            }
            other @ ChangeLockError::Busy { .. } => panic!("expected Io, got {other:?}"),
        }
    }
}

/// Proves config gives a command a 30 second wait and a 100 ms retry.
///
/// Covers: rust-loop/wait-from-config
#[test]
fn wait_from_config() {
    match WhenBusy::for_command(&Timeouts::default()) {
        WhenBusy::Wait { wait, retry } => {
            assert_eq!(wait, Duration::from_secs(30));
            assert_eq!(retry, Duration::from_millis(100));
        }
        other @ WhenBusy::Skip => panic!("expected Wait, got {other:?}"),
    }
}

/// Proves every row of the refusal-text table.
///
/// Covers: rust-loop/refusal-texts
#[test]
fn refusal_texts() {
    let task = LockHolder::new(HolderKind::Task, 4242, 0);
    let verify = LockHolder::new(HolderKind::Verify, 4243, 0);
    let command = LockHolder::new(HolderKind::Command, 4244, 0);
    let one = LockHolder::new(HolderKind::Task, 1, 0);
    let rows = [
        (
            busy("001-a", Some(task), Some(725)),
            "001-a is busy: a task (pid 4242) has held its lock for 12m 5s; wait for it to end, or run osq show 001-a to follow it",
        ),
        (
            busy("001-a", Some(verify), Some(30)),
            "001-a is busy: a verify (pid 4243) has held its lock for 30s; wait for it to end, or run osq show 001-a to follow it",
        ),
        (
            busy("001-a", Some(command), Some(5)),
            "001-a is busy: a command (pid 4244) has held its lock for 5s; try again when it ends",
        ),
        (
            busy("001-a", Some(one), Some(3725)),
            "001-a is busy: a task (pid 1) has held its lock for 1h 2m; wait for it to end, or run osq show 001-a to follow it",
        ),
        (
            busy("001-a", Some(one), Some(0)),
            "001-a is busy: a task (pid 1) has held its lock for 0s; wait for it to end, or run osq show 001-a to follow it",
        ),
        (
            busy("001-a", None, None),
            "001-a is busy: another process holds its lock; try again in a moment",
        ),
        (
            ChangeLockError::Io {
                change: "001-a".to_owned(),
                message: "Is a directory (os error 21)".to_owned(),
            },
            "change lock of 001-a could not be taken: Is a directory (os error 21)",
        ),
    ];
    for (error, text) in rows {
        assert_eq!(error.to_string(), text);
    }
    assert_error::<ChangeLockError>();
    assert!(
        busy("001-a", Some(one), Some(59))
            .to_string()
            .contains("59s")
    );
    assert!(
        busy("001-a", Some(one), Some(60))
            .to_string()
            .contains("1m 0s")
    );
    assert!(
        busy("001-a", Some(one), Some(3600))
            .to_string()
            .contains("1h 0m")
    );
}

/// Builds one refusal for the text table.
fn busy(change: &str, holder: Option<LockHolder>, age: Option<u64>) -> ChangeLockError {
    ChangeLockError::Busy {
        change: change.to_owned(),
        holder,
        age: age.map(Duration::from_secs),
    }
}

/// Proves a type implements `std::error::Error`.
fn assert_error<T: std::error::Error>() {}
