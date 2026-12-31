//! Approving an autopilot change when lint reports its plan ready.
//!
//! Implements: rust-approve/autopilot-approval

use std::fs;
use std::path::Path;

use osq_core::event::{AutoSteerOutcome, PlanLintOutcome};
use osq_core::{Envelope, Event, FeatureError};
use osq_kernel_config::load_config;
use osq_kernel_storage::{
    ChangeState, ItemApproval, frontmatter_string, item_approval, read_autopilot_marker,
    read_autopilot_stop, read_plan_run, read_queue_approval, write_autopilot_marker,
};

use super::{ApproveOptions, failed, run_approve};
use crate::reject::time;

/// Reacts to a delivered `plan_linted` event by approving the change autopilot
/// planned when every condition holds, and writes nothing otherwise.
///
/// # Errors
///
/// Returns a `Failed` error with the command `approve` when `osq.toml` cannot
/// be read or the marker cannot be written, and otherwise the approval's error
/// after putting the marker back as it was read.
///
/// Implements: rust-approve/autopilot-approval
pub(crate) fn react(root: &Path, change: &Path, envelope: &Envelope) -> Result<(), FeatureError> {
    let Event::PlanLinted(linted) = &envelope.event else {
        return Ok(());
    };
    if linted.outcome != PlanLintOutcome::Ready {
        return Ok(());
    }
    let config = load_config(root).map_err(|error| failed(&error.to_string()))?;
    if !config.autopilot.enabled || read_autopilot_stop(root).is_some() {
        return Ok(());
    }
    if ChangeState::at(change).is_approved() {
        return Ok(());
    }
    let Some(marker) = read_autopilot_marker(change) else {
        return Ok(());
    };
    let Some(record) = read_plan_run(change, Path::new("/proc")) else {
        return Ok(());
    };
    if record.outcome != AutoSteerOutcome::Ready {
        return Ok(());
    }
    let Ok(brief) = fs::read_to_string(change.join("brief.md")) else {
        return Ok(());
    };
    let Some(queue_item) = frontmatter_string(&brief, "queue_item") else {
        return Ok(());
    };
    if queue_item.trim() != marker.item {
        return Ok(());
    }
    let Some(queue_hash) = frontmatter_string(&brief, "queue_hash") else {
        return Ok(());
    };
    let Some(approval) = read_queue_approval(root) else {
        return Ok(());
    };
    if item_approval(Some(&approval), &marker.item, &queue_hash) != ItemApproval::Approved {
        return Ok(());
    }
    let mut updated = marker.clone();
    updated.queue_approval = approval.hash;
    updated.approved_at = Some(time::now());
    write_autopilot_marker(change, &updated).map_err(|error| failed(&error.to_string()))?;
    let folder = change
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    match run_approve(root, folder, ApproveOptions::default()) {
        Ok(_) => Ok(()),
        Err(error) => {
            write_autopilot_marker(change, &marker).ok();
            Err(error)
        }
    }
}
