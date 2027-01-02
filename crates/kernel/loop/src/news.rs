//! Watching the files of changes to tell a reader which changes a moment of
//! writes belonged to.
//!
//! Implements: rust-loop/change-news

mod paths;
mod trees;
mod watcher;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use notify::RecommendedWatcher;
use osq_kernel_config::Config;

use crate::wake::WakeError;
use paths::{PathNews, meaning};
use trees::{WatchSet, discover};
use watcher::{NewsMessage, watch_set};

/// The two waiting times change news uses.
///
/// Implements: rust-loop/change-news
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewsTiming {
    /// How long to gather events after the first one arrives.
    pub gather: Duration,
    /// How long to wait with no event before looking the trees up again.
    pub poll: Duration,
}

/// A cloneable handle that stops a change news reader.
///
/// Implements: rust-loop/change-news
#[derive(Clone, Debug)]
pub struct NewsStop {
    /// The channel the running wait listens on.
    sender: Sender<NewsMessage>,
    /// Whether the reader has been stopped.
    stopped: Arc<AtomicBool>,
}

impl NewsStop {
    /// Ends the running wait and every later one.
    ///
    /// Implements: rust-loop/change-news
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        let _ = self.sender.send(NewsMessage::Stop);
    }
}

/// The watcher that gives one reader the change ids a moment of writes
/// belonged to.
///
/// Implements: rust-loop/change-news
pub struct ChangeNews {
    /// The project root whose `openspec` folder is watched.
    root: PathBuf,
    /// The home directory the stacked approvals root expands against.
    home: PathBuf,
    /// The configuration the trees are looked up with.
    config: Config,
    /// The gathering and polling times.
    timing: NewsTiming,
    /// The channel the watcher and stop handle send on.
    sender: Sender<NewsMessage>,
    /// The channel the waiting reader receives from.
    receiver: Receiver<NewsMessage>,
    /// The `notify` watcher, dropped when stopped or replaced.
    watcher: Option<RecommendedWatcher>,
    /// The folders and tree record currently watched.
    targets: WatchSet,
    /// Whether the reader was stopped.
    stopped: Arc<AtomicBool>,
}

impl ChangeNews {
    /// Opens the news of a project and starts watching its change folders.
    ///
    /// # Errors
    ///
    /// Returns [`WakeError`] when a folder cannot be watched at the start.
    ///
    /// Implements: rust-loop/change-news
    pub fn open(
        root: &Path,
        home: &Path,
        config: &Config,
        timing: NewsTiming,
    ) -> Result<Self, WakeError> {
        let (sender, receiver) = mpsc::channel();
        let desired = discover(root, home, config).unwrap_or_else(|()| WatchSet::checkout(root));
        let (watcher, targets) = open_watcher(&sender, desired, root)?;
        Ok(Self {
            root: root.to_path_buf(),
            home: home.to_path_buf(),
            config: config.clone(),
            timing,
            sender,
            receiver,
            watcher: Some(watcher),
            targets,
            stopped: Arc::new(AtomicBool::new(false)),
        })
    }

    /// Gives a cloneable handle that stops this reader.
    ///
    /// Implements: rust-loop/change-news
    #[must_use]
    pub fn stopper(&self) -> NewsStop {
        NewsStop {
            sender: self.sender.clone(),
            stopped: Arc::clone(&self.stopped),
        }
    }

    /// The recursively watched folders, `<root>/openspec` first, or none
    /// after a stop.
    ///
    /// Implements: rust-loop/change-news
    #[must_use]
    pub fn watched(&self) -> Vec<PathBuf> {
        if self.is_stopped() {
            return Vec::new();
        }
        self.targets.watched()
    }

    /// Waits for a file event and gathers the events of the next moment.
    fn await_paths(&mut self) -> Awaited {
        loop {
            if self.is_stopped() {
                return Awaited::Stop;
            }
            match self.receiver.recv_timeout(self.timing.poll) {
                Ok(NewsMessage::Paths(paths)) => {
                    if self.relevant(&paths) {
                        return Awaited::Paths(paths);
                    }
                }
                Err(RecvTimeoutError::Timeout) => match self.refresh(&[]) {
                    Refreshed::Same => {}
                    Refreshed::Changed => return Awaited::Empty,
                    Refreshed::Stop => return Awaited::Stop,
                },
                Ok(NewsMessage::Stop) | Err(RecvTimeoutError::Disconnected) => {
                    return Awaited::Stop;
                }
            }
        }
    }

    /// Gathers every event for the next gathering time, or stops.
    fn gather(&mut self, paths: &mut Vec<PathBuf>) -> bool {
        let Some(deadline) = Instant::now().checked_add(self.timing.gather) else {
            return true;
        };
        loop {
            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                return true;
            };
            if remaining.is_zero() {
                return true;
            }
            match self.receiver.recv_timeout(remaining) {
                Ok(NewsMessage::Paths(more)) => paths.extend(more),
                Err(RecvTimeoutError::Timeout) => return true,
                Ok(NewsMessage::Stop) | Err(RecvTimeoutError::Disconnected) => return false,
            }
        }
    }

    /// Turns gathered paths into the sorted change ids they name.
    fn item(&self, paths: &[PathBuf]) -> Vec<u64> {
        let mut ids = BTreeSet::new();
        let mut anything = false;
        for path in paths {
            match self.meaning(path) {
                PathNews::Change(id) => {
                    ids.insert(id);
                }
                PathNews::Anything => anything = true,
                PathNews::Nothing => {}
            }
        }
        if anything {
            Vec::new()
        } else {
            ids.into_iter().collect()
        }
    }

    /// Looks the trees up and swaps the watcher when they changed or an
    /// event named a watched folder.
    fn refresh(&mut self, paths: &[PathBuf]) -> Refreshed {
        if self.is_stopped() {
            return Refreshed::Stop;
        }
        let Ok(desired) = discover(&self.root, &self.home, &self.config) else {
            return Refreshed::Same;
        };
        if !desired.differs_from(&self.targets) && !self.targets.named(paths) {
            return Refreshed::Same;
        }
        let Ok(watcher) = watch_set(&self.sender, &desired) else {
            return Refreshed::Same;
        };
        let old = self.watcher.replace(watcher);
        drop(old);
        self.targets = desired;
        Refreshed::Changed
    }

    /// Whether any path of an event may have changed something.
    fn relevant(&self, paths: &[PathBuf]) -> bool {
        paths
            .iter()
            .any(|path| !matches!(self.meaning(path), PathNews::Nothing))
    }

    /// What one path means under the current watches.
    fn meaning(&self, path: &Path) -> PathNews {
        meaning(
            path,
            &self.targets.openspec,
            &self.targets.folders,
            self.targets.tree_record.as_deref(),
            self.targets.state.as_deref(),
        )
    }

    /// Whether the reader was stopped.
    fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }
}

impl Iterator for ChangeNews {
    type Item = Vec<u64>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_stopped() {
            self.watcher = None;
            self.targets = WatchSet::checkout(&self.root);
            return None;
        }
        let mut paths = match self.await_paths() {
            Awaited::Paths(paths) => paths,
            Awaited::Empty => {
                while self.receiver.try_recv().is_ok() {}
                if self.is_stopped() {
                    self.watcher = None;
                    self.targets = WatchSet::checkout(&self.root);
                    return None;
                }
                return Some(Vec::new());
            }
            Awaited::Stop => {
                self.watcher = None;
                self.targets = WatchSet::checkout(&self.root);
                return None;
            }
        };
        if !self.gather(&mut paths) {
            self.watcher = None;
            self.targets = WatchSet::checkout(&self.root);
            return None;
        }
        let item = self.item(&paths);
        match self.refresh(&paths) {
            Refreshed::Same => Some(item),
            Refreshed::Changed => {
                while self.receiver.try_recv().is_ok() {}
                if self.is_stopped() {
                    self.watcher = None;
                    self.targets = WatchSet::checkout(&self.root);
                    return None;
                }
                Some(Vec::new())
            }
            Refreshed::Stop => {
                self.watcher = None;
                self.targets = WatchSet::checkout(&self.root);
                None
            }
        }
    }
}

/// What waiting for the first file event gave.
enum Awaited {
    /// The first relevant event's paths.
    Paths(Vec<PathBuf>),
    /// Looking the trees up found new ones, so the item is empty.
    Empty,
    /// The reader was stopped.
    Stop,
}

/// What looking the trees up again decided.
enum Refreshed {
    /// The watches stayed as they were.
    Same,
    /// The watcher was replaced, so the item is empty.
    Changed,
    /// The reader was stopped.
    Stop,
}

/// Opens a watcher over the desired set, falling back to the checkout alone.
fn open_watcher(
    sender: &Sender<NewsMessage>,
    desired: WatchSet,
    root: &Path,
) -> Result<(RecommendedWatcher, WatchSet), WakeError> {
    if let Ok(watcher) = watch_set(sender, &desired) {
        Ok((watcher, desired))
    } else {
        let checkout = WatchSet::checkout(root);
        let watcher = watch_set(sender, &checkout)?;
        Ok((watcher, checkout))
    }
}
