//! The `notify` watcher behind change news and the messages it sends.
//!
//! Implements: rust-loop/change-news

use std::path::PathBuf;
use std::sync::mpsc::Sender;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};

use crate::wake::{WakeError, wakes_kind};

use super::trees::WatchSet;

/// One message a change news reader waits for.
pub(crate) enum NewsMessage {
    /// The paths of one file event that wakes the loop by its kind.
    Paths(Vec<PathBuf>),
    /// The news reader was stopped.
    Stop,
}

/// Builds the `notify` watcher that sends its event paths.
fn new_watcher(
    sender: &Sender<NewsMessage>,
    path: &std::path::Path,
) -> Result<RecommendedWatcher, WakeError> {
    let messages = sender.clone();
    let watcher = notify::recommended_watcher(move |result: notify::Result<Event>| {
        if let Ok(event) = result
            && wakes_kind(event.kind)
        {
            let _ = messages.send(NewsMessage::Paths(event.paths));
        }
    })
    .map_err(|error| WakeError::at(path, &error))?;
    Ok(watcher)
}

/// Watches every folder of the given set.
pub(crate) fn watch_set(
    sender: &Sender<NewsMessage>,
    targets: &WatchSet,
) -> Result<RecommendedWatcher, WakeError> {
    let mut watcher = new_watcher(sender, &targets.openspec)?;
    watcher
        .watch(&targets.openspec, RecursiveMode::Recursive)
        .map_err(|error| WakeError::at(&targets.openspec, &error))?;
    for folder in &targets.folders {
        watcher
            .watch(folder, RecursiveMode::Recursive)
            .map_err(|error| WakeError::at(folder, &error))?;
    }
    for folder in targets
        .record_folder()
        .into_iter()
        .chain(targets.state.as_deref())
    {
        watcher
            .watch(folder, RecursiveMode::NonRecursive)
            .map_err(|error| WakeError::at(folder, &error))?;
    }
    Ok(watcher)
}
