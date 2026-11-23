//! Proves `approve` waits for a change's live planner.

mod support;

use std::process;

use osq_core::event::AutoSteerOutcome;
use osq_kernel_storage::{PlanRunRecord, write_plan_run};

use support::{current_seal, exists, run, scratch, valid_change};

/// The time every row's record names.
const AT: &str = "2026-11-21T10:05:00.000Z";

/// A pid no process has, so its `/proc` entry is missing.
const GONE_PID: u32 = u32::MAX - 1;

/// What one row of "Approve waits for a live planner" gives.
enum Expected {
    /// The row approves the change and writes its seal.
    Approved,
    /// The row refuses with this message after `approve failed: `.
    Refused(&'static str),
}

/// Proves every row of "Approve waits for a live planner".
///
/// Covers: rust-approve/approve-waits-for-a-live-planner
#[test]
fn approve_waits_for_a_live_planner() {
    let seen = process::id();
    let rows: [(&str, Option<PlanRunRecord>, Expected); 4] = [
        ("none", None, Expected::Approved),
        (
            "running-live",
            Some(running(Some(seen))),
            Expected::Refused(
                "a planner is running for 001-a since 2026-11-21 10:05 UTC; approve after it finishes",
            ),
        ),
        (
            "running-gone",
            Some(running(Some(GONE_PID))),
            Expected::Approved,
        ),
        ("ready", Some(ready()), Expected::Approved),
    ];
    for (name, record, expected) in rows {
        let root = scratch(&format!("planner-{name}"));
        valid_change(&root, "001-a");
        if let Some(mut record) = record {
            if record.outcome == AutoSteerOutcome::Ready {
                record.hash = Some(current_seal(&root, "001-a"));
            }
            write_plan_run(&root.join("openspec/changes/001-a"), &record)
                .expect("the record is written");
        }
        let result = run(&root, "1");
        match expected {
            Expected::Approved => {
                let output = result.unwrap_or_else(|error| panic!("{name}: {error}"));
                assert!(output.text.starts_with("Approved 001 (001-a)\n"), "{name}");
                assert!(
                    exists(&root, "openspec/changes/001-a/.run/approved"),
                    "{name}: the seal is written"
                );
            }
            Expected::Refused(message) => {
                let error = result.expect_err("the live planner refuses the approval");
                assert_eq!(
                    error.to_string(),
                    format!("approve failed: {message}"),
                    "{name}"
                );
                assert!(
                    !exists(&root, "openspec/changes/001-a/.run/approved"),
                    "{name}: no seal is written"
                );
            }
        }
    }
}

/// A `running` record at [`AT`] held by `pid`.
///
/// Implements: rust-approve/live-planner-refusal
fn running(pid: Option<u32>) -> PlanRunRecord {
    PlanRunRecord {
        outcome: AutoSteerOutcome::Running,
        changed: Vec::new(),
        at: AT.to_owned(),
        pid,
        hash: None,
        detail: None,
    }
}

/// A `ready` record at [`AT`] whose hash the test fills in.
///
/// Implements: rust-approve/live-planner-refusal
fn ready() -> PlanRunRecord {
    PlanRunRecord {
        outcome: AutoSteerOutcome::Ready,
        changed: vec!["proposal.md".to_owned()],
        at: AT.to_owned(),
        pid: None,
        hash: None,
        detail: None,
    }
}
