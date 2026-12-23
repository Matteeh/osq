//! The `queue approve` command: record every item's hash and clear a stop.

use std::fs;
use std::io;
use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_storage::{QueueApprovalEntry, write_queue_approval};
use osq_kernel_vcs::{GitVcs, Vcs};

use super::{Scan, read_queue_file, scan};
use crate::next::date::utc_timestamp;

/// The command name a failure is reported with.
const COMMAND: &str = "queue";

/// Runs `queue approve` on `root` at `now_ms`, returning the approval line.
///
/// Implements: rust-plan/queue-approve
pub(crate) fn run_approve(root: &Path, now_ms: i64) -> Result<String, FeatureError> {
    let scan = scan(root, COMMAND)?;
    let items = read_queue_file(root, COMMAND)?;
    let entries: Vec<QueueApprovalEntry> = items
        .iter()
        .map(|item| QueueApprovalEntry {
            slug: item.slug.clone(),
            hash: item.hash.clone(),
        })
        .collect();
    let approver = approver(&scan)?;
    let approved_at = utc_timestamp(now_ms);
    let approval = write_queue_approval(root, &entries, &approver, &approved_at)
        .map_err(|error| FeatureError::failed(COMMAND, error.to_string()))?;
    clear_stop(root)?;
    let mut text = format!("Approved {} queue items ({})", entries.len(), approval.hash);
    if !scan.config.autopilot.enabled {
        text.push_str(
            "\nAutopilot is off; set enabled under [autopilot] in osq.toml to run the queue",
        );
    }
    Ok(text)
}

/// The git user as `Name <email>` from the project's git root, or empty.
///
/// Implements: rust-plan/queue-approve
fn approver(scan: &Scan) -> Result<String, FeatureError> {
    if !scan.config.vcs.enabled {
        return Ok(String::new());
    }
    let Some(git_root) = scan.git_root.as_deref() else {
        return Ok(String::new());
    };
    let vcs = GitVcs::new(git_root).with_timeouts(&scan.config.timeouts);
    let name = config_value(&vcs, "user.name")?;
    let email = config_value(&vcs, "user.email")?;
    Ok(format!("{name} <{email}>"))
}

/// One git config value, or empty text when it is unset.
///
/// Implements: rust-plan/queue-approve
fn config_value(vcs: &GitVcs, key: &str) -> Result<String, FeatureError> {
    vcs.config_value(key)
        .map(Option::unwrap_or_default)
        .map_err(|error| FeatureError::failed(COMMAND, error.to_string()))
}

/// Removes `openspec/.run/autopilot-stop.md` when it exists.
///
/// Implements: rust-plan/queue-approve
fn clear_stop(root: &Path) -> Result<(), FeatureError> {
    let path = root.join("openspec").join(".run").join("autopilot-stop.md");
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(FeatureError::failed(COMMAND, error.to_string())),
    }
}
