//! Proves archive recovery and the archive command's change lock.

mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use osq_core::event::DoneData;
use osq_core::{Envelope, Event, Feature, FeatureError, Reaction};
use osq_feature_archive::ArchiveFeature;
use osq_kernel_loop::{
    ChangeLock, HolderKind, LockHolder, LockOutcome, WhenBusy, take_change_lock,
};

use support::{copy_tree, fixture, run, scratch, tree};

/// The fixture change the tests archive.
const CHANGE: &str = "openspec/changes/007-sample";

/// The archived folder relative to a project root.
const ARCHIVED: &str = "openspec/changes/archive/007-sample";

/// The record file inside the fixture change.
const RECORD: &str = "openspec/changes/007-sample/.run/archive-specs.json";

/// The fixed time the test event carries.
const AT: &str = "2026-10-21T08:10:00.000Z";

/// Proves a stopped archive runs again from the command and from `react`.
///
/// Covers: rust-archive/stopped-archive-runs-again
#[test]
fn stopped_archive_runs_again() {
    let command = stopped("recovery-runs-command");
    let expected_command = scratch("recovery-runs-command-expected");
    run(&expected_command, &["007"]).expect("the fresh archive succeeds");
    let output = run(&command, &["007"]).expect("the stopped archive runs again");
    assert_eq!(output.text, ARCHIVED);
    assert_eq!(
        without_timed(tree(&command)),
        without_timed(tree(&expected_command)),
        "the command puts the living specs back and archives"
    );

    let reacted = stopped("recovery-runs-react");
    let expected_react = scratch("recovery-runs-react-expected");
    run(&expected_react, &["007"]).expect("the fresh archive succeeds");
    let change = reacted.join(CHANGE);
    let output = ArchiveFeature
        .react(&Reaction::new(&reacted, &change, &done("2", AT)))
        .expect("the reaction archives the stopped change");
    assert_eq!(output.text, "");
    assert_eq!(
        without_timed(tree(&reacted)),
        without_timed(tree(&expected_react)),
        "react puts the living specs back and archives"
    );
}

/// Proves recovery happens before a red verify and its failure restores the specs.
///
/// Covers: rust-archive/stopped-archive-fails-its-verify
#[test]
fn stopped_archive_fails_its_verify() {
    let root = stopped("recovery-red-verify");
    fs::write(root.join("verify.cjs"), "process.exit(1);\n").expect("the verifier is made red");

    let error = run(&root, &["007"]).expect_err("the red verify fails the archive");
    assert_eq!(
        error.to_string(),
        "archive failed: 007-sample: verify of task 1 failed"
    );
    assert_eq!(
        tree(&root.join("openspec/specs")),
        tree(&fixture().join("openspec/specs")),
        "the living specs are the fixture's"
    );
    assert!(
        !root.join(CHANGE).join(".run/archive-specs.json").exists(),
        "the stopped record is gone"
    );
}

/// Proves a record that cannot be put back stays and fails the archive.
///
/// Covers: rust-archive/record-that-cannot-be-put-back
#[test]
fn record_that_cannot_be_put_back() {
    let rows = ["not json", "{\"openspec/specs/alpha\":\"x\"}"];
    for (index, row) in rows.iter().enumerate() {
        let root = scratch(&format!("recovery-bad-record-{index}"));
        let record = root.join(RECORD);
        fs::write(&record, row).expect("the bad record is written");

        let error = run(&root, &["007"]).expect_err("the bad record fails the archive");
        let prefix = "archive failed: 007-sample holds .run/archive-specs.json from a stopped archive, and it could not be put back: ";
        assert!(
            error.to_string().starts_with(prefix),
            "row {index}: {error}"
        );
        assert_failed(&error);
        assert_eq!(
            fs::read_to_string(&record).expect("the record reads"),
            *row,
            "row {index}: the record stays"
        );
        let mut expected = tree(&fixture());
        let mut actual = tree(&root);
        expected.remove(RECORD);
        actual.remove(RECORD);
        assert_eq!(actual, expected, "row {index}: nothing else changes");
    }
}

/// Proves a change whose lock another writer holds is refused unchanged.
///
/// Covers: rust-archive/archive-of-a-busy-change
#[test]
fn archive_of_a_busy_change() {
    let root = stopped("recovery-busy");
    let change = root.join(CHANGE);
    let holder = LockHolder::new(HolderKind::Task, 4242, 1000);
    let _lock = held(
        take_change_lock(&change, "007-sample", &holder, WhenBusy::Skip)
            .expect("the test takes the lock"),
    );
    let before = tree(&root);

    let error = run(&root, &["007"]).expect_err("the busy change is refused");
    let prefix = "archive failed: 007-sample is busy: a task (pid 4242) has held its lock for ";
    assert!(
        error.to_string().starts_with(prefix),
        "the refusal names the holder: {error}"
    );
    assert_failed(&error);
    assert_eq!(tree(&root), before, "the refusal writes nothing");
}

/// Proves a change moved while its lock was awaited fails after the move.
///
/// Covers: rust-archive/change-moved-while-archive-waited
#[test]
fn change_moved_while_archive_waited() {
    let root = scratch("recovery-moved");
    let change = root.join(CHANGE);
    let holder = LockHolder::now(HolderKind::Command);
    let lock = held(
        take_change_lock(&change, "007-sample", &holder, WhenBusy::Skip)
            .expect("the test takes the lock"),
    );
    let archived = root.join(ARCHIVED);
    let started = Instant::now();
    let mover = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        fs::create_dir_all(archived.parent().expect("the archive has a parent"))
            .expect("the archive folder is created");
        fs::rename(&change, &archived).expect("the change folder moves");
        drop(lock);
    });

    let error = run(&root, &["007"]).expect_err("the move is refused");
    let elapsed = started.elapsed();
    mover.join().expect("the mover ends");
    assert_eq!(
        error.to_string(),
        "archive failed: 007-sample was moved while archive waited for its lock; run osq show 007-sample to see where it is"
    );
    assert!(
        elapsed >= Duration::from_millis(300),
        "the archive waited for the lock: {elapsed:?}"
    );
    assert!(
        !root.join(CHANGE).exists(),
        "the active change folder is gone"
    );
}

/// Proves a successful command archive forgets an earlier failed try.
///
/// Covers: rust-archive/command-archive-forgets-a-failed-try
#[test]
fn command_archive_forgets_a_failed_try() {
    let root = scratch("recovery-tried");
    fs::write(root.join(CHANGE).join(".run/archive-tried"), "earlier\n")
        .expect("the earlier try is written");

    run(&root, &["007"]).expect("the change archives");

    assert!(root.join(ARCHIVED).is_dir(), "the change archives");
    assert!(
        !root.join(ARCHIVED).join(".run/archive-tried").exists(),
        "the archived folder holds no tried record"
    );
}

/// Leaves a scratch copy as an archive killed during its verifies leaves it.
fn stopped(name: &str) -> PathBuf {
    let root = scratch(name);
    let whole = scratch(&format!("{name}-whole"));
    run(&whole, &["007"]).expect("the whole archive succeeds");
    let record = record_text(&root);
    fs::write(root.join(CHANGE).join(".run/archive-specs.json"), record)
        .expect("the stopped record is written");
    let specs = root.join("openspec/specs");
    fs::remove_dir_all(&specs).expect("the living specs are removed");
    copy_tree(&whole.join("openspec/specs"), &specs);
    root
}

/// The archive record the living files get: each living text, or null.
fn record_text(root: &Path) -> String {
    let mut record: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut capabilities: Vec<String> = fs::read_dir(root.join(CHANGE).join("specs"))
        .expect("the delta specs folder reads")
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    capabilities.sort();
    for capability in capabilities {
        for name in ["spec.md", "osq.yml"] {
            let relative = format!("openspec/specs/{capability}/{name}");
            let text = fs::read_to_string(root.join(&relative)).ok();
            record.insert(relative, text);
        }
    }
    serde_json::to_string(&record).expect("the record serializes")
}

/// Gives the held lock or panics when the test's lock was not taken.
fn held(outcome: LockOutcome) -> ChangeLock {
    match outcome {
        LockOutcome::Held(lock) => lock,
        LockOutcome::Skipped => panic!("the test's lock is free"),
    }
}

/// Builds a `done` event for one task.
fn done(task: &str, at: &str) -> Envelope {
    Envelope {
        timestamp: at.to_owned(),
        event: Event::Done(DoneData {
            task: task.to_owned(),
        }),
    }
}

/// Asserts the error is the archive command's failure.
fn assert_failed(error: &FeatureError) {
    match error {
        FeatureError::Failed { command, .. } => assert_eq!(command, "archive"),
        other => panic!("expected a failed error, got {other:?}"),
    }
}

/// A tree without the files whose bytes hold times.
fn without_timed(entries: BTreeMap<String, Option<Vec<u8>>>) -> BTreeMap<String, Option<Vec<u8>>> {
    entries
        .into_iter()
        .filter(|(path, _)| !is_timed(path))
        .collect()
}

/// Whether one project-relative path lies in `.run/logs` or `.run/events`.
fn is_timed(path: &str) -> bool {
    path.split('/')
        .collect::<Vec<_>>()
        .windows(2)
        .any(|pair| pair[0] == ".run" && matches!(pair[1], "logs" | "events"))
}
