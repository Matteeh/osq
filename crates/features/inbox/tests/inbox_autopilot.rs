//! Proves the autopilot planner items the inbox lists.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::Feature;
use osq_core::Invocation;
use osq_core::event::AutoSteerOutcome;
use osq_feature_inbox::InboxFeature;
use osq_kernel_storage::{
    AutopilotMarker, PlanRunRecord, change_folder_seal, write_autopilot_marker, write_plan_run,
};

/// The timestamp every record carries.
const AT: &str = "2026-11-29T10:00:00.000Z";

/// What a row writes as the change's plan run.
#[derive(Clone, Copy)]
enum RecordKind {
    /// A finished record whose hash is the folder's seal.
    Finished(AutoSteerOutcome),
    /// A finished record whose hash is not the folder's seal.
    BadHash,
    /// A running record with the given process id.
    Running(u32),
    /// A running record with this test process's id.
    RunningLive,
}

/// One row of the "Autopilot planner outcomes" table.
struct Row {
    /// The row's scratch folder name.
    name: &'static str,
    /// Whether the change holds an autopilot marker.
    marker: bool,
    /// The plan-run record the change holds, if any.
    record: Option<RecordKind>,
    /// The row's one needs-you line.
    line: &'static str,
}

/// Every row of the "Autopilot planner outcomes" table.
const ROWS: &[Row] = &[
    Row {
        name: "failed",
        marker: true,
        record: Some(RecordKind::Finished(AutoSteerOutcome::Failed)),
        line: "  001: A — autopilot planner failed — osq plan 001",
    },
    Row {
        name: "unchanged",
        marker: true,
        record: Some(RecordKind::Finished(AutoSteerOutcome::Unchanged)),
        line: "  001: A — autopilot planner unchanged — osq plan 001",
    },
    Row {
        name: "lint-red",
        marker: true,
        record: Some(RecordKind::Finished(AutoSteerOutcome::LintRed)),
        line: "  001: A — autopilot planner lint_red — osq plan 001",
    },
    Row {
        name: "timed-out",
        marker: true,
        record: Some(RecordKind::Finished(AutoSteerOutcome::TimedOut)),
        line: "  001: A — autopilot planner timed_out — osq plan 001",
    },
    Row {
        name: "running-dead-pid",
        marker: true,
        record: Some(RecordKind::Running(u32::MAX)),
        line: "  001: A — autopilot planner failed — osq plan 001",
    },
    Row {
        name: "running-live-pid",
        marker: true,
        record: Some(RecordKind::RunningLive),
        line: "  001: A — osq approve 001",
    },
    Row {
        name: "ready",
        marker: true,
        record: Some(RecordKind::Finished(AutoSteerOutcome::Ready)),
        line: "  001: A — osq approve 001",
    },
    Row {
        name: "failed-bad-hash",
        marker: true,
        record: Some(RecordKind::BadHash),
        line: "  001: A — osq approve 001",
    },
    Row {
        name: "no-record",
        marker: true,
        record: None,
        line: "  001: A — osq approve 001",
    },
    Row {
        name: "no-marker",
        marker: false,
        record: Some(RecordKind::Finished(AutoSteerOutcome::Failed)),
        line: "  001: A — osq approve 001",
    },
];

/// A fresh scratch project root named after one test and row.
fn project(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("inbox_autopilot")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    root
}

/// A fresh empty scratch home named after `root`.
fn home_for(root: &Path) -> PathBuf {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let name = root
        .strip_prefix(base)
        .unwrap_or(root)
        .to_string_lossy()
        .replace(['/', '\\'], "_");
    let home = base.join(format!("{name}_home"));
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).expect("the scratch home is created");
    home
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file's parent exists"))
        .expect("the file's parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Writes the change's autopilot marker.
fn write_marker(folder: &Path) {
    write_autopilot_marker(
        folder,
        &AutopilotMarker {
            item: String::from("a"),
            queue_approval: String::from("sha256:1"),
            created_at: String::from(AT),
            planner_started_at: None,
            approved_at: None,
        },
    )
    .expect("the autopilot marker is written");
}

/// Writes the change's plan-run record.
fn write_record(folder: &Path, kind: RecordKind) {
    let seal = change_folder_seal(folder).expect("the folder seal is computed");
    let (outcome, hash, pid) = match kind {
        RecordKind::Finished(outcome) => (outcome, Some(seal.as_str().to_owned()), None),
        RecordKind::BadHash => (
            AutoSteerOutcome::Failed,
            Some(String::from("sha256:0")),
            None,
        ),
        RecordKind::Running(pid) => (AutoSteerOutcome::Running, None, Some(pid)),
        RecordKind::RunningLive => (AutoSteerOutcome::Running, None, Some(std::process::id())),
    };
    write_plan_run(
        folder,
        &PlanRunRecord {
            outcome,
            changed: Vec::new(),
            at: String::from(AT),
            pid,
            hash,
            detail: None,
        },
    )
    .expect("the plan-run record is written");
}

/// Builds the scratch project for a row and returns its root.
fn row_project(name: &str, row: &Row) -> PathBuf {
    let root = project(name);
    let folder = root.join("openspec/changes/001-a");
    write(
        &folder.join("proposal.md"),
        "---\ntitle: A\nverify: cargo test\n---\n## Goal\n\nA.\n",
    );
    if row.marker {
        write_marker(&folder);
    }
    if let Some(record) = row.record {
        write_record(&folder, record);
    }
    root
}

/// Runs the inbox command on a root with a scratch home.
fn inbox(root: &Path, args: &[&str]) -> String {
    let invocation = Invocation::new(
        root,
        "inbox",
        args.iter().map(|arg| (*arg).to_owned()).collect(),
    );
    InboxFeature::new()
        .with_home(home_for(root))
        .run(&invocation)
        .expect("inbox succeeds")
        .text
}

/// The full text one needs-you line gives.
fn needs_text(line: &str) -> String {
    format!("Needs you\n{line}\nRunning\n  (none)\nLanded since last look\n  (none)\n")
}

/// Proves every row of the "Autopilot planner outcomes" table.
///
/// Covers: rust-inbox/autopilot-planner-outcomes
#[test]
fn autopilot_planner_outcomes() {
    for row in ROWS {
        let root = row_project(row.name, row);
        assert_eq!(inbox(&root, &[]), needs_text(row.line), "{}", row.name);
    }
}

/// Proves the autopilot planner item's JSON object.
///
/// Covers: rust-inbox/autopilot-planner-item-in-json
#[test]
fn autopilot_planner_item_in_json() {
    let root = row_project("json", &ROWS[0]);
    assert_eq!(
        inbox(&root, &["--json"]),
        r#"{
  "needsYou": [
    {
      "kind": "planning",
      "change": {
        "id": "001",
        "title": "A"
      },
      "task": null,
      "command": "osq plan 001",
      "autopilotPlanner": {
        "outcome": "failed"
      }
    }
  ],
  "running": [],
  "landed": []
}
"#
    );
}
