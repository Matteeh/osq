//! Proves the loop's wake source: faked signals coalesce, a file write wakes
//! the loop, and the watched `.run` folders follow the running changes.

mod pass_support;

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use osq_kernel_loop::{Wake, Woke};
use pass_support::{active_change, scratch, write_file};

/// Writes an empty file at a path whose folder already exists.
fn write_at(path: &Path) {
    fs::write(path, "").expect("the file is written");
}

/// Proves that signals sent together give one more pass only.
///
/// Covers: rust-loop/faked-signals-coalesce
#[test]
fn faked_signals_coalesce() {
    let rows = [
        (0, Woke::Timeout, Woke::Timeout),
        (1, Woke::Signal, Woke::Timeout),
        (3, Woke::Signal, Woke::Timeout),
    ];
    for (signals, first, second) in rows {
        let mut wake = Wake::new();
        for _ in 0..signals {
            wake.sender().wake();
        }
        assert_eq!(
            wake.wait(Duration::from_millis(50)),
            first,
            "{signals} signals before the first wait"
        );
        assert_eq!(
            wake.wait(Duration::from_millis(50)),
            second,
            "{signals} signals before the second wait"
        );
    }
}

/// Proves that a wake with no watcher records no `.run` folder.
///
/// Covers: rust-loop/faked-signals-coalesce
#[test]
fn new_wake_records_no_run_folder() {
    let root = scratch("loop_wake_files", "new-root");
    let run = root.join("a").join(".run");
    fs::create_dir_all(&run).expect("the run folder is created");
    let mut wake = Wake::new();
    wake.watch_runs(&[run])
        .expect("a wake with no watcher records nothing");
    assert_eq!(wake.watched().len(), 0);
}

/// Proves that the row's file write wakes the loop or stays bookkeeping.
///
/// Covers: rust-loop/a-file-write-wakes-the-loop
#[test]
fn a_file_write_wakes_the_loop() {
    let rows = [
        ("tasks/1.md", Woke::Signal, 10_000_u64),
        (".run/delivery.lock", Woke::Timeout, 300),
        (".run/delivered/run", Woke::Timeout, 300),
    ];
    for (index, (relative, expected, millis)) in rows.into_iter().enumerate() {
        let root = scratch("loop_wake_files", &format!("write-{index}"));
        let change = active_change(&root, "001-a");
        fs::create_dir_all(change.join("tasks")).expect("the tasks folder is created");
        fs::create_dir_all(change.join(".run").join("delivered"))
            .expect("the delivery folder is created");
        let mut wake = Wake::watching(&root).expect("the root is watched");
        let started = Instant::now();
        write_file(&root, &format!("openspec/changes/001-a/{relative}"), "");
        let outcome = wake.wait(Duration::from_millis(millis));
        assert_eq!(outcome, expected, "{relative}");
        if expected == Woke::Signal {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "{relative} woke in under 5 seconds"
            );
        }
    }
}

/// Proves that an event that is not a create, modify or remove wakes nothing.
///
/// Covers: rust-loop/a-file-write-wakes-the-loop
#[test]
fn opening_a_file_wakes_nothing() {
    let root = scratch("loop_wake_files", "open");
    let change = active_change(&root, "001-a");
    write_file(&change, "tasks/1.md", "");
    let mut wake = Wake::watching(&root).expect("the root is watched");
    let file = File::open(change.join("tasks").join("1.md")).expect("the task file opens");
    let outcome = wake.wait(Duration::from_millis(300));
    drop(file);
    assert_eq!(outcome, Woke::Timeout);
}

/// Proves the watched `.run` folders for one row and the signal a write gives.
///
/// Covers: rust-loop/watched-run-folders-follow-the-changes
#[test]
fn watched_run_folders_follow_the_changes() {
    /// One row: its label, its calls' folder names and its expected folders.
    type WatchRow<'a> = (&'a str, &'a [&'a [&'a str]], &'a [&'a str]);
    let rows: [WatchRow; 4] = [
        ("both", &[&["a", "b"]], &["a", "b"]),
        ("remove", &[&["a", "b"], &["b"]], &["b"]),
        ("missing", &[&["a", "c"]], &["a"]),
        ("inside", &[&["root"]], &[]),
    ];
    for (index, (label, calls, expected)) in rows.into_iter().enumerate() {
        let root = scratch("loop_wake_files", &format!("watched-{index}-{label}"));
        let outside = scratch("loop_wake_files", &format!("outside-{index}-{label}"));
        let a = outside.join("a").join(".run");
        let b = outside.join("b").join(".run");
        for folder in [&a, &b] {
            fs::create_dir_all(folder).expect("the run folder is created");
        }
        let change = active_change(&root, "001-a");
        let inside = change.join(".run");
        fs::create_dir_all(&inside).expect("the change's run folder is created");
        let mut wake = Wake::watching(&root).expect("the root is watched");
        for call in calls {
            let runs: Vec<PathBuf> = call
                .iter()
                .map(|name| {
                    if *name == "root" {
                        inside.clone()
                    } else {
                        outside.join(name).join(".run")
                    }
                })
                .collect();
            wake.watch_runs(&runs).expect("the run folders are watched");
        }
        let mut watched = vec![root.join("openspec")];
        watched.extend(expected.iter().map(|name| outside.join(name).join(".run")));
        watched.sort();
        let mut actual = wake.watched();
        actual.sort();
        assert_eq!(actual, watched, "{label}");

        if label == "remove" {
            write_at(&a.join("old"));
            assert_eq!(
                wake.wait(Duration::from_millis(300)),
                Woke::Timeout,
                "a removed run folder stops waking"
            );
        }
        let written = match label {
            "remove" => &b,
            "inside" => &inside,
            _ => &a,
        };
        write_at(&written.join("event"));
        assert_eq!(
            wake.wait(Duration::from_secs(10)),
            Woke::Signal,
            "{label} wakes from a watched folder"
        );
    }
}
