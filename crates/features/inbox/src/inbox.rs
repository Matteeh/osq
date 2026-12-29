//! Reads the inbox's three groups without writing anything.

use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_storage::{
    read_after_land_failure, read_autopilot_stop, read_queue_approval, read_queue_entries,
    read_queue_titles,
};

use crate::cursor;
use crate::groups::{self, landed, running};
use crate::needs;
use crate::read;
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
        items.push(needs::after_land(&changes.root, failure));
    }
    if let Some(item) = groups::validator::item(&changes.all) {
        items.push(item);
    }
    if let Some(stop) = stop.as_ref() {
        items.push(needs::autopilot_stopped(&changes.all, &queue, stop));
    }
    if let Some(approval) = read_queue_approval(root).as_ref() {
        let entries = read_queue_entries(root);
        items.extend(needs::queue_items(&entries, Some(approval)));
    }
    items.extend(needs::circles(&changes.all, &changes.circles));
    items.extend(needs::archive_stopped(&changes.all, &changes.paths));
    let mut needs_you = needs::sort(items);
    if let Some(item) = strays::item(root, &changes.config, &changes.paths, home, proc_root) {
        needs_you.push(item);
    }
    let running = groups::running::items(&changes.all, &changes.pauses, now_ms);
    let landed = groups::landed::items(&changes.root, last_look);
    Ok(Inbox {
        needs_you,
        running,
        landed,
    })
}
