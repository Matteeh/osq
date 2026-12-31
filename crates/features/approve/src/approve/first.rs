//! Recording when a person first approved a change, and since when they could.

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use osq_core::FeatureError;
use osq_core::event::ApprovedData;
use osq_kernel_storage::{ChangeState, is_state_path};

use super::steered;
use crate::reject::time;

/// Appends the first approval's `approved` event to `target`'s change stream.
///
/// `source` is the plan the person approved, whose files say when it was last
/// edited, and `target` the copy that is sealed; they are one folder with git
/// off. A plan that was approved before gets no second first approval.
///
/// # Errors
///
/// Returns a `Failed` error with the command `approve` when the event cannot
/// be written.
///
/// Implements: rust-approve/approval-time
pub(super) fn record(source: &Path, target: &Path, seal: &str) -> Result<(), FeatureError> {
    if ChangeState::at(source).is_approved() {
        return Ok(());
    }
    steered::append(
        target,
        ApprovedData {
            hash: seal.to_owned(),
            targets: Vec::new(),
            plan_edited_at: last_edit(source).map(|edited| time::format_millis(millis(edited))),
        },
    )
}

/// The newest modification time of the plan's own files, or `None` without any.
fn last_edit(folder: &Path) -> Option<SystemTime> {
    fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name != "plan-prompt.md" && !is_state_path(&name)
        })
        .filter_map(|entry| match entry.file_type().ok()? {
            kind if kind.is_dir() => last_edit(&entry.path()),
            _ => entry.metadata().ok()?.modified().ok(),
        })
        .max()
}

/// A time as milliseconds since the Unix epoch.
fn millis(at: SystemTime) -> i64 {
    at.duration_since(UNIX_EPOCH).map_or(0, |elapsed| {
        i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
    })
}
