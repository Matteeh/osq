//! Proves the next step names a live planner and a usage pause.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Feature, Invocation};
use osq_feature_show::ShowFeature;

/// The proposal every change in this test writes.
const PROPOSAL: &str = "---\ntitle: A works\nverify: node --test tests/a.test.ts\nfeatures:\n  reads: []\n---\n## Goal\n\nA works.\n\n## Human steps\n\n### Before approval\n\nNone\n\n### After landing\n\nNone\n";
/// The single task every change in this test writes.
const TASK: &str = "---\ntitle: When a runs, it works\nverify: node --test tests/a.test.ts\nscope:\n  - src/a.ts\n---\n## Acceptance\n\n- [ ] A works.\n";
/// The fixed time the planner's record began.
const PLANNER_START: &str = "2026-10-02T09:30:59.000Z";
/// A pid no process holds.
const DEAD_PID: u32 = 2_147_483_646;
/// A pause time far after the test's clock.
const FUTURE_UNTIL: &str = "2126-01-02T03:04:59.000Z";
/// A pause time before the test's clock.
const PAST_UNTIL: &str = "2026-10-02T03:04:05.000Z";

/// The planner record a row writes.
#[derive(Clone, Copy)]
enum Planner {
    /// No planner record.
    None,
    /// A record whose process, this test's, is alive.
    Live,
    /// A record whose process has ended.
    Ended,
}

/// One row of "Next step of a planned or paused change".
struct Row {
    /// The row's name.
    name: &'static str,
    /// The planner record the row writes.
    planner: Planner,
    /// Whether the row writes `.run/approved`.
    approved: bool,
    /// The pause's `until`, when the row writes one.
    pause: Option<&'static str>,
    /// Whether task 1 has a dead `verify_red` marker.
    dead: bool,
    /// The expected next-step line after `Next: `.
    next: &'static str,
    /// The expected JSON state.
    state: &'static str,
    /// The expected JSON detail, when there is one.
    detail: Option<&'static str>,
    /// The expected JSON command.
    command: &'static str,
}

/// The seven rows of "Next step of a planned or paused change".
fn rows() -> [Row; 7] {
    [
        Row {
            name: "live planner",
            planner: Planner::Live,
            approved: false,
            pause: None,
            dead: false,
            next: "planning (since 2026-10-02 09:30 UTC) — osq show 001",
            state: "planning",
            detail: Some("since 2026-10-02 09:30 UTC"),
            command: "osq show 001",
        },
        Row {
            name: "ended planner",
            planner: Planner::Ended,
            approved: false,
            pause: None,
            dead: false,
            next: "ready for approval — osq approve 001",
            state: "ready-for-approval",
            detail: None,
            command: "osq approve 001",
        },
        Row {
            name: "approved live planner",
            planner: Planner::Live,
            approved: true,
            pause: None,
            dead: false,
            next: "running (no task runs right now) — osq show 001",
            state: "running",
            detail: Some("no task runs right now"),
            command: "osq show 001",
        },
        Row {
            name: "approved future pause",
            planner: Planner::None,
            approved: true,
            pause: Some(FUTURE_UNTIL),
            dead: false,
            next: "running (paused until 2126-01-02 03:04 UTC) — osq show 001",
            state: "running",
            detail: Some("paused until 2126-01-02 03:04 UTC"),
            command: "osq show 001",
        },
        Row {
            name: "approved past pause",
            planner: Planner::None,
            approved: true,
            pause: Some(PAST_UNTIL),
            dead: false,
            next: "running (no task runs right now) — osq show 001",
            state: "running",
            detail: Some("no task runs right now"),
            command: "osq show 001",
        },
        Row {
            name: "unapproved future pause",
            planner: Planner::None,
            approved: false,
            pause: Some(FUTURE_UNTIL),
            dead: false,
            next: "ready for approval — osq approve 001",
            state: "ready-for-approval",
            detail: None,
            command: "osq approve 001",
        },
        Row {
            name: "approved pause and dead task",
            planner: Planner::None,
            approved: true,
            pause: Some(FUTURE_UNTIL),
            dead: true,
            next: "dead — osq retry 001 1",
            state: "dead",
            detail: None,
            command: "osq retry 001 1",
        },
    ]
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// A fresh scratch root for one row.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("show_next_records")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    root
}

/// The `.run/plan-run.md` text for a planner starting at the fixed time.
fn plan_run(pid: u32) -> String {
    format!("---\noutcome: running\nchanged: []\nat: {PLANNER_START}\npid: {pid}\n---\n")
}

/// Writes the change folder a row describes and returns its project root.
fn setup(name: &str, planner: Planner, approved: bool, pause: Option<&str>, dead: bool) -> PathBuf {
    let root = scratch(name);
    let folder = root.join("openspec/changes/001-a");
    write(&folder.join("proposal.md"), PROPOSAL);
    write(&folder.join("tasks/1.md"), TASK);
    if approved {
        write(&folder.join(".run/approved"), "sha\n");
    }
    let pid = match planner {
        Planner::None => None,
        Planner::Live => Some(std::process::id()),
        Planner::Ended => Some(DEAD_PID),
    };
    if let Some(pid) = pid {
        write(&folder.join(".run/plan-run.md"), &plan_run(pid));
    }
    if let Some(until) = pause {
        write(
            &folder.join(".run/paused.md"),
            &format!("---\ntask: \"1\"\nuntil: \"{until}\"\nsource: harness\n---\n"),
        );
    }
    if dead {
        write(
            &folder.join(".run/dead/1.md"),
            "---\nreason: verify_red\n---\n",
        );
    }
    root
}

/// Runs one subcommand on a project root.
fn run(root: &Path, command: &str, args: Vec<String>) -> String {
    ShowFeature
        .run(&Invocation::new(root, command, args))
        .expect("the command runs")
        .text
}

/// The first line that starts with `prefix`, trimmed.
fn line(text: &str, prefix: &str) -> String {
    text.lines()
        .find(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line starts with {prefix}"))
        .trim()
        .to_owned()
}

/// Checks one row's show text, status text and JSON next step.
fn check_row(row: &Row) {
    let root = setup(row.name, row.planner, row.approved, row.pause, row.dead);
    let show = run(&root, "show", vec!["1".to_owned()]);
    assert_eq!(
        line(&show, "Next: "),
        format!("Next: {}", row.next),
        "{} show",
        row.name
    );
    let status = run(&root, "status", Vec::new());
    assert_eq!(
        line(&status, "  next: "),
        format!("next: {}", row.next),
        "{} status",
        row.name
    );
    let json = run(&root, "show", vec!["1".to_owned(), "--json".to_owned()]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("the JSON parses");
    let next = &value["next"];
    assert_eq!(
        next["state"].as_str(),
        Some(row.state),
        "{} state",
        row.name
    );
    assert_eq!(next["detail"].as_str(), row.detail, "{} detail", row.name);
    assert_eq!(
        next["command"].as_str(),
        Some(row.command),
        "{} command",
        row.name
    );
}

/// Proves the next step of a planned or paused change in every row.
///
/// Covers: rust-show/next-step-of-a-planned-or-paused-change
#[test]
fn next_step_of_a_planned_or_paused_change() {
    for row in rows() {
        check_row(&row);
    }
}

/// Proves an archived change ignores a live planner and a holding pause.
///
/// Covers: rust-show/next-step-of-a-planned-or-paused-change
#[test]
fn archived_change_with_live_planner_and_pause_is_landed() {
    let root = scratch("archived");
    let folder = root.join("openspec/changes/archive/001-a");
    write(&folder.join("proposal.md"), PROPOSAL);
    write(&folder.join("tasks/1.md"), TASK);
    write(
        &folder.join(".run/plan-run.md"),
        &plan_run(std::process::id()),
    );
    write(
        &folder.join(".run/paused.md"),
        &format!("---\ntask: \"1\"\nuntil: \"{FUTURE_UNTIL}\"\nsource: harness\n---\n"),
    );
    let show = run(&root, "show", vec!["1".to_owned()]);
    assert_eq!(line(&show, "Next: "), "Next: landed");
}
