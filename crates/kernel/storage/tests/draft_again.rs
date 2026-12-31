//! Proves resetting a change to a draft keeps only its manifest and plan log.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::Envelope;
use osq_core::Event;
use osq_core::event::RejectedData;
use osq_kernel_storage::{ChangeState, EventStream, StateRecord};

/// A fresh scratch folder for one test row.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("draft_again")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the scratch folder");
    folder
}

/// The names in `folder` in byte order, or none when it cannot be read.
fn names(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

/// Proves a change returns to a draft and keeps its manifest and plan log.
///
/// Covers: rust-storage/a-draft-again
#[test]
fn a_draft_again() {
    let change = scratch("a_draft_again");
    let state = ChangeState::at(&change);
    state
        .reset_to_draft()
        .expect("resetting a change without records succeeds");
    assert!(
        !change.join(".run").exists(),
        "the first reset creates nothing"
    );

    let manifest = "manifest text\n";
    let plan_log = "plan log text\n";
    state
        .write(StateRecord::Manifest, manifest)
        .expect("write the manifest");
    state
        .write(StateRecord::PlanLog, plan_log)
        .expect("write the plan log");
    state
        .write(StateRecord::Approval, "approved\n")
        .expect("write the approval");
    state
        .write(StateRecord::StackedOn, "stacked\n")
        .expect("write the stacked-on record");
    state
        .write(StateRecord::Done("1"), "done\n")
        .expect("write the done record");
    state
        .write(StateRecord::Regressed("change"), "regressed\n")
        .expect("write the regressed record");
    let event = Envelope {
        timestamp: String::from("2026-10-17T10:00:00.000Z"),
        event: Event::Rejected(RejectedData {
            reason: String::from("wrong idea"),
        }),
    };
    state
        .append_event(EventStream::Change, &event)
        .expect("append one event");

    state
        .reset_to_draft()
        .expect("resetting a change with records succeeds");

    assert_eq!(
        names(&change.join(".run")),
        vec![String::from("manifest.json"), String::from("plan.jsonl")]
    );
    assert_eq!(
        state.read(StateRecord::Manifest),
        Some(String::from(manifest))
    );
    assert_eq!(
        state.read(StateRecord::PlanLog),
        Some(String::from(plan_log))
    );
}
