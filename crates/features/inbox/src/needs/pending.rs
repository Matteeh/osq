//! The after-land-failed and autopilot-stopped needs-you items.
//!
//! Both are pure functions of the snapshots, the records and the queue titles.

use osq_core::parse_change_id;
use osq_kernel_storage::{
    AfterLandFailure, AutopilotStop, ChangeSnapshot, ItemApproval, Location, QueueApproval,
    QueueEntry, QueueTitle, item_approval,
};

use super::{AutopilotFacts, Item, Kind, QueueApprovalState, QueueFacts};

/// The one item a failed after-land command contributes.
///
/// Implements: rust-inbox/after-land-failed-item
pub(crate) fn after_land(snapshots: &[ChangeSnapshot], failure: &AfterLandFailure) -> Item {
    let id = match leading_digits(&failure.change) {
        Some(digits) => digits.to_owned(),
        None => failure.change.clone(),
    };
    let title = snapshots
        .iter()
        .find(|snapshot| {
            snapshot.location == Location::Archived && snapshot.folder == failure.change
        })
        .and_then(|snapshot| snapshot.title.clone())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| failure.change.clone());
    Item::new(
        &id,
        &title,
        None,
        Kind::AfterLandFailed,
        format!("osq land {id}"),
    )
}

/// The one item an autopilot stop contributes.
///
/// Implements: rust-inbox/autopilot-stopped-item
pub(crate) fn autopilot_stopped(
    snapshots: &[ChangeSnapshot],
    queue: &[QueueTitle],
    stop: &AutopilotStop,
) -> Item {
    let id = stop.change.clone().unwrap_or_else(|| stop.item.clone());
    let title = match &stop.change {
        Some(change) => change_title(snapshots, change),
        None => queue_title(queue, &stop.item),
    };
    let facts = AutopilotFacts {
        reason: stop.reason.clone(),
        item: stop.item.clone(),
        change: stop.change.clone(),
        detail: stop.detail.clone(),
    };
    Item::new(
        &id,
        &title,
        None,
        Kind::AutopilotStopped(facts),
        stop.command.clone(),
    )
}

/// The items of the queue entries the approval does not cover.
///
/// Implements: rust-inbox/queue-approval-items
pub(crate) fn queue_items(entries: &[QueueEntry], approval: Option<&QueueApproval>) -> Vec<Item> {
    entries
        .iter()
        .filter_map(|entry| queue_item(entry, approval))
        .collect()
}

/// One queue entry's item, or `None` when the approval covers it.
///
/// Implements: rust-inbox/queue-approval-items
fn queue_item(entry: &QueueEntry, approval: Option<&QueueApproval>) -> Option<Item> {
    let state = match item_approval(approval, &entry.slug, &entry.hash) {
        ItemApproval::Approved => return None,
        ItemApproval::Changed => QueueApprovalState::Changed,
        ItemApproval::Unapproved => QueueApprovalState::Unapproved,
    };
    let title = if entry.title.is_empty() {
        entry.slug.clone()
    } else {
        entry.title.clone()
    };
    let facts = QueueFacts {
        slug: entry.slug.clone(),
        approval: state,
    };
    Some(Item::new(
        &entry.slug,
        &title,
        None,
        Kind::QueueItem(facts),
        String::from("osq queue approve"),
    ))
}

/// The title of the first listed change whose folder the change id names.
fn change_title(snapshots: &[ChangeSnapshot], change: &str) -> String {
    let id = parse_change_id(change, false).ok();
    snapshots
        .iter()
        .find(|snapshot| id.as_ref().is_some_and(|id| id.names(&snapshot.folder)))
        .and_then(|snapshot| snapshot.title.clone())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| change.to_owned())
}

/// The queue title for a slug, or the slug when the queue names none.
fn queue_title(queue: &[QueueTitle], slug: &str) -> String {
    queue
        .iter()
        .find(|item| item.slug == slug)
        .map(|item| item.title.clone())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| slug.to_owned())
}

/// The digits a string leads with, or `None` without any.
fn leading_digits(text: &str) -> Option<&str> {
    let end = text
        .char_indices()
        .take_while(|(_, character)| character.is_ascii_digit())
        .map(|(index, character)| index + character.len_utf8())
        .last()?;
    Some(&text[..end])
}
