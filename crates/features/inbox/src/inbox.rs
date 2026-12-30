//! Reads the inbox's three groups without writing anything.

use std::path::Path;

use osq_core::{FeatureError, parse_change_id};
use osq_kernel_storage::{
    AfterLandFailure, AutopilotStop, ChangeSnapshot, Location, QueueTitle, read_after_land_failure,
    read_autopilot_stop, read_queue_approval, read_queue_entries, read_queue_titles,
    validator_failing,
};

use crate::cursor;
use crate::groups::{self, landed, running};
use crate::needs;
use crate::read::{self, Changes};
use crate::strays;

/// The three groups the inbox prints, read for one clock and home.
pub(crate) struct Inbox {
    /// The Needs you group's items.
    pub(crate) needs_you: Vec<needs::Item>,
    /// The Running group's items.
    pub(crate) running: Vec<running::Item>,
    /// The Landed since last look group's items.
    pub(crate) landed: Vec<landed::Item>,
}

/// Reads the three groups of `root`, reading the cursor and writing nothing.
///
/// # Errors
///
/// Returns [`FeatureError::failed`] when the config, git or a change folder
/// cannot be read.
pub(crate) fn read(
    root: &Path,
    now_ms: i64,
    home: Option<&Path>,
    proc_root: Option<&Path>,
) -> Result<Inbox, FeatureError> {
    let changes = read::changes(root)?;
    let last_look = home.and_then(|home| cursor::read(root, home));
    let after_land = home.and_then(|home| read_after_land_failure(root, home));
    let stop = read_autopilot_stop(root);
    let queue = read_queue_titles(root);
    let mut items = needs::needs_you(&changes.all, &changes.autopilot);
    items.extend(needs::archived(&changes.archived));
    if let Some(failure) = after_land.as_ref() {
        items.push(after_land_item(&changes, failure)?);
    }
    if let Some(item) = validator_item(&changes)? {
        items.push(item);
    }
    if let Some(stop) = stop.as_ref() {
        items.push(autopilot_item(&changes, &queue, stop)?);
    }
    if let Some(approval) = read_queue_approval(root).as_ref() {
        let entries = read_queue_entries(root);
        items.extend(needs::queue_items(&entries, Some(approval)));
    }
    items.extend(needs::circles(&changes.all, &changes.circles));
    items.extend(needs::archive_stopped(&changes.all, &changes.all_paths));
    let mut needs_you = needs::sort(items);
    if let Some(item) = strays::item(root, &changes.config, &changes.paths, home, proc_root) {
        needs_you.push(item);
    }
    let running = groups::running::items(&changes.all, &changes.pauses, now_ms);
    let landed = landed_items(&changes, last_look)?;
    Ok(Inbox {
        needs_you,
        running,
        landed,
    })
}

/// The after-land-failed item, reading its archived change in full when present.
fn after_land_item(
    changes: &Changes,
    failure: &AfterLandFailure,
) -> Result<needs::Item, FeatureError> {
    let title = match changes.root_archived_entry(&failure.change) {
        Some(entry) => {
            let snapshot = read::snapshot(entry)?;
            title_or(&snapshot, &failure.change)
        }
        None => failure.change.clone(),
    };
    Ok(needs::after_land(failure, &title))
}

/// The validator-failing item, reading its archived change in full.
fn validator_item(changes: &Changes) -> Result<Option<needs::Item>, FeatureError> {
    let Some(record) = validator_failing(&changes.archived_events) else {
        return Ok(None);
    };
    let Some(entry) = changes.archived_entry(&record.change) else {
        return Ok(None);
    };
    let snapshot = read::snapshot(entry)?;
    Ok(Some(groups::validator::item(&record, &snapshot)))
}

/// The autopilot-stopped item, reading a named archived change in full.
fn autopilot_item(
    changes: &Changes,
    queue: &[QueueTitle],
    stop: &AutopilotStop,
) -> Result<needs::Item, FeatureError> {
    let title = match stop.change.as_deref() {
        Some(change) => change_title(changes, change)?,
        None => queue_title(queue, &stop.item),
    };
    Ok(needs::autopilot_stopped(stop, &title))
}

/// The title of the change a stop names, else the text as written.
fn change_title(changes: &Changes, change: &str) -> Result<String, FeatureError> {
    let Ok(id) = parse_change_id(change, false) else {
        return Ok(change.to_owned());
    };
    if let Some(snapshot) = changes
        .all
        .iter()
        .find(|snapshot| snapshot.location == Location::Active && id.names(&snapshot.folder))
    {
        return Ok(title_or(snapshot, change));
    }
    if let Some(entry) = changes
        .archived_events
        .iter()
        .map(|events| &events.entry)
        .find(|entry| id.names(&entry.folder))
    {
        let snapshot = read::snapshot(entry)?;
        return Ok(title_or(&snapshot, change));
    }
    if let Some(snapshot) = changes
        .all
        .iter()
        .find(|snapshot| snapshot.location == Location::Rejected && id.names(&snapshot.folder))
    {
        return Ok(title_or(snapshot, change));
    }
    Ok(change.to_owned())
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

/// A snapshot's non-empty title, else the fallback text.
fn title_or(snapshot: &ChangeSnapshot, fallback: &str) -> String {
    snapshot
        .title
        .clone()
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

/// The landed items: pick by archive time, then read the picked changes.
fn landed_items(
    changes: &Changes,
    last_look: Option<i64>,
) -> Result<Vec<landed::Item>, FeatureError> {
    let mut items = Vec::new();
    for record in landed::pick(changes.root_archived(), last_look) {
        let snapshot = read::snapshot(&record.entry)?;
        let archived_at = record.archived_at.as_deref().unwrap_or_default();
        items.push(landed::item(&snapshot, archived_at));
    }
    Ok(items)
}
