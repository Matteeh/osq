//! The needs-you items for active done changes whose archive stopped.

use std::path::{Path, PathBuf};

use osq_core::TaskStatus;
use osq_kernel_storage::{ChangeSnapshot, Location, archive_tried};

use super::{Item, Kind, change_id};

/// The stopped-archive items for active done changes whose archive stopped.
///
/// Implements: rust-inbox/archive-stopped-items
pub(crate) fn archive_stopped(snapshots: &[ChangeSnapshot], paths: &[PathBuf]) -> Vec<Item> {
    snapshots
        .iter()
        .zip(paths)
        .filter_map(|(snapshot, path)| item(snapshot, path))
        .collect()
}

/// One change's item when its archive stopped.
fn item(snapshot: &ChangeSnapshot, path: &Path) -> Option<Item> {
    if snapshot.location != Location::Active
        || !snapshot.approved
        || snapshot.tasks.is_empty()
        || snapshot.state.record().regressed
        || !snapshot
            .state
            .tasks()
            .values()
            .all(|task| task.status == TaskStatus::Done)
        || !archive_tried(path)
    {
        return None;
    }
    let id = change_id(snapshot);
    let title = snapshot.title.clone().unwrap_or_default();
    Some(Item::new(
        &id,
        &title,
        None,
        Kind::ArchiveStopped,
        format!("osq archive {id}"),
    ))
}
