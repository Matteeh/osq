//! Proves the loop recovers and archives a change killed after its last marker.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use osq_cli::features;
use osq_core::{Event, parse_event_line};
use osq_kernel_loop::{LaneMode, Loop, LoopSetup};
use osq_kernel_storage::change_folder_seal;

/// The change folder relative to the repository root.
const CHANGE: &str = "openspec/changes/001-a";

/// The archived folder relative to the repository root.
const ARCHIVED: &str = "openspec/changes/archive/001-a";

/// The config with an executor whose pi binary does not exist.
const CONFIG: &str = "[executor]\nharness = \"pi\"\n\n[pi]\nbin = \"/nonexistent/osq-pi\"\n";

/// The change's proposal, with a verify that passes.
const PROPOSAL: &str = "---\ntitle: A change killed after the last marker\ndepends_on: []\nverify: \"true\"\n---\n## Goal\n\nRecover a change whose run stopped after its last task's marker.\n\n## Verify\n\n`true`\n";

/// The change's one task, with a verify that passes.
const TASK_FILE: &str = "---\ntitle: When run, it works\nverify: \"true\"\nverify_starts: any\nscope:\n  - src/**\nentry: []\n---\n## Acceptance\n\n- [ ] When run, it works\n";

/// The change's task list, already ticked.
const TASKS: &str = "# Tasks\n\n## 1. A\n\n- [x] 1. When run, it works\n";

/// The task's event stream before the optional done line.
const EVENTS: &str = "{\"type\":\"started\",\"timestamp\":\"2026-01-01T00:00:00.000Z\",\"data\":{\"harness\":\"pi\"}}\n{\"type\":\"exited\",\"timestamp\":\"2026-01-01T00:00:01.000Z\",\"data\":{\"exitCode\":0}}\n";

/// The done event of the task.
const DONE_LINE: &str =
    "{\"type\":\"done\",\"timestamp\":\"2026-01-01T00:00:02.000Z\",\"data\":{\"task\":\"1\"}}\n";

/// The task's done marker.
const DONE_MARKER: &str = "---\nscope_hash: sha256:00\n---\n";

/// Proves the loop finishes and archives a crash after the last marker.
///
/// Covers: rust-cli/killed-after-the-last-marker
#[test]
fn killed_after_the_last_marker() {
    for with_done in [false, true] {
        let name = if with_done {
            "crash-recovery-with-done"
        } else {
            "crash-recovery-without-done"
        };
        let root = build(name, with_done);
        let now = now_ms();
        let mut loop_ = Loop::new(LoopSetup {
            root: root.clone(),
            registry: features,
            lane_mode: LaneMode::UntilStopped,
        });

        for _ in 0..2 {
            loop_.pass(now).expect("the pass runs");
            assert!(
                loop_.wait_lanes(Duration::from_secs(10)),
                "{name}: the lanes finish"
            );
        }

        assert!(
            root.join(ARCHIVED).is_dir(),
            "{name}: the change is archived"
        );
        assert!(
            !root.join(CHANGE).exists(),
            "{name}: the active change is gone"
        );
        let events = fs::read_to_string(root.join(ARCHIVED).join(".run/events/1.jsonl"))
            .expect("the archived task stream reads");
        let done = events
            .lines()
            .filter(|line| matches!(parse_event_line(line), Ok(envelope) if matches!(envelope.event, Event::Done(_))))
            .count();
        assert_eq!(done, 1, "{name}: the archived stream holds one done line");
    }
}

/// Builds a scratch repository holding one approved change killed at its end.
fn build(name: &str, with_done: bool) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("crash_recovery")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, "osq.toml", CONFIG);
    let change = root.join(CHANGE);
    write(&change, "proposal.md", PROPOSAL);
    write(&change, "tasks/1.md", TASK_FILE);
    write(&change, "tasks.md", TASKS);
    let events = if with_done {
        format!("{EVENTS}{DONE_LINE}")
    } else {
        EVENTS.to_owned()
    };
    write(&change, ".run/events/1.jsonl", events);
    write(&change, ".run/done/1", DONE_MARKER);
    write(&change, ".run/output/1.jsonl", "");
    let now = now_ms();
    let pid = exited_pid();
    write(
        &change,
        ".run/running/1.pid",
        format!("{{\"pid\":{pid},\"startedAt\":{now}}}"),
    );
    let seal = change_folder_seal(&change).expect("the change folder seals");
    write(&change, ".run/approved", format!("{}\n", seal.as_str()));
    root
}

/// The current epoch time in milliseconds.
fn now_ms() -> i64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the epoch");
    i64::try_from(elapsed.as_millis()).expect("the time fits in i64")
}

/// The pid of a short program that has already exited.
fn exited_pid() -> u32 {
    let mut child = Command::new("/bin/sh")
        .args(["-c", "exit 0"])
        .spawn()
        .expect("the short program starts");
    let pid = child.id();
    let status = child.wait().expect("the short program is reaped");
    assert!(status.success(), "the short program exits successfully");
    pid
}

/// Writes one file under `root`, creating its folders.
fn write(root: &Path, relative: &str, contents: impl AsRef<[u8]>) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the file's folders are created");
    }
    fs::write(path, contents).expect("the file is written");
}

/// Runs git in `root` with isolated settings, giving its standard output.
fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("git writes text")
}
