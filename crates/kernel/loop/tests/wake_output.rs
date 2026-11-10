//! Proves task output writes do not wake the loop while an event write does.

mod pass_support;

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::Path;
use std::time::{Duration, Instant};

use osq_kernel_loop::{Wake, Woke};
use pass_support::{active_change, scratch};

/// Appends one line to a file, creating it when it is missing.
fn append(path: &Path) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the file is opened");
    writeln!(file, "line").expect("the line is written");
}

/// Proves that a task's output write sends no signal, and an event write does.
///
/// Covers: rust-loop/task-output-does-not-wake-the-loop
#[test]
fn task_output_does_not_wake_the_loop() {
    let rows = [
        ("output-line", "output/1.jsonl", Woke::Timeout, 300_u64),
        ("output-exit", "output/1.exit", Woke::Timeout, 300),
        ("event", "events/1.jsonl", Woke::Signal, 10_000),
    ];
    for (row, relative, expected, millis) in rows {
        let root = scratch("wake_output", row);
        let change = active_change(&root, "001-a");
        fs::create_dir_all(change.join(".run").join("output"))
            .expect("the output folder is created");
        fs::create_dir_all(change.join(".run").join("events"))
            .expect("the events folder is created");
        let mut wake = Wake::watching(&root).expect("the root is watched");
        let started = Instant::now();
        append(&change.join(".run").join(relative));
        let outcome = wake.wait(Duration::from_millis(millis));
        assert_eq!(outcome, expected, "{row}");
        if expected == Woke::Signal {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "{row} woke in under 5 seconds"
            );
        }
    }
}
