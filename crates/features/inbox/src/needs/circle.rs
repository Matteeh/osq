//! The needs-you items for circles of stacked approvals.

use osq_core::StackCircle;
use osq_kernel_storage::ChangeSnapshot;

use super::{CircleFacts, Item, Kind, change_id};

/// The circle items for the circles the stacked approvals wait in.
///
/// Implements: rust-inbox/circle-items
pub(crate) fn circles(snapshots: &[ChangeSnapshot], circles: &[StackCircle]) -> Vec<Item> {
    circles
        .iter()
        .map(|circle| circle_item(snapshots, circle))
        .collect()
}

/// One circle's item, headed by the change to reject.
fn circle_item(snapshots: &[ChangeSnapshot], circle: &StackCircle) -> Item {
    let listed = snapshots
        .iter()
        .find(|snapshot| snapshot.folder == circle.reject);
    let id = listed.map_or_else(|| circle.reject.clone(), change_id);
    let title = listed
        .and_then(|snapshot| snapshot.title.clone())
        .unwrap_or_default();
    let facts = CircleFacts {
        changes: circle.folders.clone(),
        detail: circle.detail(),
    };
    Item::new(
        &id,
        &title,
        None,
        Kind::WaitingCircle(facts),
        circle.command(),
    )
}
