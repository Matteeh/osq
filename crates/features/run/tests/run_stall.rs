//! Proves a task whose harness writes nothing dies as a timeout naming the stall.

mod support;

use std::time::{Duration, Instant};

use support::{FOLDER, TASK};

/// The fake pi's executable path, made absolute for `pi.bin`.
fn fake_pi() -> String {
    support::fixture("fake-pi")
        .join("run.sh")
        .to_string_lossy()
        .into_owned()
}

/// Proves a silent task stalls as a timeout and leaves no process record.
///
/// Covers: rust-run/a-silent-task-stalls
#[test]
fn a_silent_task_stalls() {
    let root = support::repo("start-stall");
    support::write(&root, "fake-pi-mode", "hang");
    support::write(
        &root,
        "osq.toml",
        format!(
            "[executor]\nharness = \"pi\"\n\n[pi]\nbin = \"{}\"\n\n[timeouts]\ntaskStallSeconds = 1\ntaskTimeoutSeconds = 60\n",
            fake_pi()
        ),
    );
    let started = Instant::now();
    let result = support::run(&root, &[FOLDER, TASK]);
    let elapsed = started.elapsed();
    assert_eq!(
        result.expect_err("the start stalls").to_string(),
        format!("run failed: task {TASK} of {FOLDER} died: timeout")
    );
    assert!(
        elapsed < Duration::from_secs(8),
        "the stall is stopped in under 8 seconds, took {elapsed:?}"
    );
    assert_eq!(
        support::read_text(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/dead/{TASK}.md")
        ),
        "---\nreason: timeout\n---\nTask stalled: no output for 1 seconds; osq stopped its process group.\n"
    );
    assert!(
        !support::exists(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/running/{TASK}.process.json")
        ),
        "the process record is gone"
    );
}
