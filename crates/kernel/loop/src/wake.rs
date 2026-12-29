//! The loop's wake source: the file events that end its sleep, and the
//! coalescing of signals that arrive while a pass runs.
//!
//! Implements: rust-loop/wake-source

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use notify::event::EventKind;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};

/// The only message a wake signal carries: nothing.
type Signal = ();

/// Why a wake source could not watch a folder.
///
/// Implements: rust-loop/wake-source
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WakeError {
    /// The folder whose watch failed.
    pub path: PathBuf,
    /// The `notify` error's text.
    pub message: String,
}

impl WakeError {
    /// Builds an error from a folder and the `notify` error it raised.
    pub(crate) fn at(path: &Path, error: &notify::Error) -> Self {
        Self {
            path: path.to_path_buf(),
            message: error.to_string(),
        }
    }
}

/// A cloneable handle that sends one data-free wake signal.
///
/// Implements: rust-loop/wake-source
#[derive(Clone, Debug)]
pub struct WakeSender {
    /// The wake source's signal channel.
    sender: Sender<Signal>,
}

impl WakeSender {
    /// Sends one signal, which a later wait coalesces with any others.
    ///
    /// Implements: rust-loop/wake-source
    pub fn wake(&self) {
        let _ = self.sender.send(());
    }
}

/// What a wait on a wake source gave.
///
/// Implements: rust-loop/wake-source
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Woke {
    /// A signal arrived.
    Signal,
    /// The timeout passed with no signal.
    Timeout,
}

/// The loop's only source of news that something changed between passes.
///
/// Implements: rust-loop/wake-source
pub struct Wake {
    /// The signal channel's sender.
    sender: Sender<Signal>,
    /// The signal channel's receiver.
    receiver: Receiver<Signal>,
    /// The project root whose `openspec` folder is watched, if any.
    root: Option<PathBuf>,
    /// The `notify` watcher, which stops its watches when dropped.
    watcher: Option<RecommendedWatcher>,
    /// The `.run` folders watched below the root, outside `openspec`.
    watched_runs: BTreeSet<PathBuf>,
}

impl Wake {
    /// Builds a wake source that watches no file.
    ///
    /// Implements: rust-loop/wake-source
    #[must_use]
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            sender,
            receiver,
            root: None,
            watcher: None,
            watched_runs: BTreeSet::new(),
        }
    }

    /// Builds a wake source that watches `<root>/openspec/` recursively.
    ///
    /// # Errors
    ///
    /// Returns [`WakeError`] when the watcher cannot be built or the folder
    /// cannot be watched.
    ///
    /// Implements: rust-loop/wake-source
    pub fn watching(root: &Path) -> Result<Self, WakeError> {
        let openspec = root.join("openspec");
        let mut wake = Self::new();
        let signals = wake.sender.clone();
        let mut watcher = notify::recommended_watcher(move |result: notify::Result<Event>| {
            if let Ok(event) = result
                && wakes(&event)
            {
                let _ = signals.send(());
            }
        })
        .map_err(|error| WakeError::at(&openspec, &error))?;
        watcher
            .watch(&openspec, RecursiveMode::Recursive)
            .map_err(|error| WakeError::at(&openspec, &error))?;
        wake.root = Some(root.to_path_buf());
        wake.watcher = Some(watcher);
        Ok(wake)
    }

    /// Gives a cloneable handle whose `wake` sends one signal.
    ///
    /// Implements: rust-loop/wake-source
    #[must_use]
    pub fn sender(&self) -> WakeSender {
        WakeSender {
            sender: self.sender.clone(),
        }
    }

    /// Makes the watched `.run` folders exactly the given existing ones
    /// outside `<root>/openspec/`.
    ///
    /// # Errors
    ///
    /// Returns [`WakeError`] when a folder cannot be watched or unwatched.
    ///
    /// Implements: rust-loop/wake-source
    pub fn watch_runs(&mut self, runs: &[PathBuf]) -> Result<(), WakeError> {
        let Some(root) = self.root.as_ref() else {
            return Ok(());
        };
        let openspec = root.join("openspec");
        let desired: BTreeSet<PathBuf> = runs
            .iter()
            .filter(|run| run.is_dir() && !run.starts_with(&openspec))
            .cloned()
            .collect();
        let removed: Vec<PathBuf> = self.watched_runs.difference(&desired).cloned().collect();
        for path in removed {
            self.unwatch(&path)?;
            self.watched_runs.remove(&path);
        }
        let added: Vec<PathBuf> = desired.difference(&self.watched_runs).cloned().collect();
        for path in added {
            self.watch(&path)?;
            self.watched_runs.insert(path);
        }
        Ok(())
    }

    /// Gives `<root>/openspec` when watched, then the watched `.run` folders.
    ///
    /// Implements: rust-loop/wake-source
    #[must_use]
    pub fn watched(&self) -> Vec<PathBuf> {
        let mut watched: Vec<PathBuf> =
            self.root.iter().map(|root| root.join("openspec")).collect();
        watched.extend(self.watched_runs.iter().cloned());
        watched
    }

    /// Waits for a signal or the timeout, then drops every other waiting
    /// signal so they give exactly one more pass.
    ///
    /// Implements: rust-loop/wake-source
    #[must_use]
    pub fn wait(&mut self, timeout: Duration) -> Woke {
        let woke = if timeout.is_zero() {
            if self.receiver.try_recv().is_ok() {
                Woke::Signal
            } else {
                Woke::Timeout
            }
        } else {
            match self.receiver.recv_timeout(timeout) {
                Ok(()) => Woke::Signal,
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => Woke::Timeout,
            }
        };
        while self.receiver.try_recv().is_ok() {}
        woke
    }

    /// Watches one folder recursively.
    fn watch(&mut self, path: &Path) -> Result<(), WakeError> {
        let Some(watcher) = self.watcher.as_mut() else {
            return Ok(());
        };
        watcher
            .watch(path, RecursiveMode::Recursive)
            .map_err(|error| WakeError::at(path, &error))
    }

    /// Stops watching one folder.
    fn unwatch(&mut self, path: &Path) -> Result<(), WakeError> {
        let Some(watcher) = self.watcher.as_mut() else {
            return Ok(());
        };
        watcher
            .unwatch(path)
            .map_err(|error| WakeError::at(path, &error))
    }
}

impl Default for Wake {
    /// Builds a wake source that watches no file.
    fn default() -> Self {
        Self::new()
    }
}

/// Whether an event should send a wake signal: its kind is a create, a
/// modify or a remove, and not every path it names is the loop's own
/// bookkeeping.
fn wakes(event: &Event) -> bool {
    wakes_kind(event.kind) && event.paths.iter().any(|path| !bookkeeping(path))
}

/// Whether an event's kind is a create, a modify or a remove.
pub(crate) fn wakes_kind(kind: EventKind) -> bool {
    matches!(
        kind,
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
    )
}

/// Whether a path is one of the loop's own bookkeeping: a `delivery.lock`,
/// anything under a `.run/delivered/` folder, or anything under a
/// `.run/output/` folder a running task's harness writes.
pub(crate) fn bookkeeping(path: &Path) -> bool {
    let lock = path.file_name().is_some_and(|name| name == "delivery.lock");
    lock || path
        .ancestors()
        .any(|folder| folder.ends_with(".run/delivered") || folder.ends_with(".run/output"))
}
