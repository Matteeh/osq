//! The one door through which other crates reach a change's state files.
//!
//! As ADR 034 section 4 says, only the storage kernel knows which files hold
//! what osq records about one change. This module holds the value that names
//! a change's folder, and its parts hold the event, marker, cursor and lock
//! operations built on it.

/// Knowing which records were committed.
mod commits;
/// Copying records and streams to put them back.
mod copy;
/// Reading and writing delivery cursors.
mod cursor;
/// Appending events to a change's streams.
mod events;
/// Giving every file of a change or a project for a copy that leaves osq.
mod export;
/// Giving a run's working files and logs.
mod files;
/// Importing state files into a new database.
mod import;
/// Holding a change's lock file.
mod lock;
/// Writing a marker with its event.
mod marker;
/// Reading the records and event streams of a change.
mod records;
/// Holding a task for one run.
mod running;
/// What runs in a change and which state a watcher watches.
mod watch;
/// Writing a record and keeping an ended attempt.
mod write;

use std::path::{Path, PathBuf};

pub use commits::StateTask;
pub use copy::StateCopy;
pub use cursor::{CursorError, DeliveryCursor};
pub use events::EventStream;
pub use export::{StoredFile, stored_change_files, stored_project_files};
pub use import::{ImportCount, ImportError, import_state};
pub use lock::ChangeLockFile;
pub use marker::Marker;
pub use records::{StateRecord, is_state_path};
pub use running::{TaskHold, TaskHolder};
pub use watch::{EventFile, StateFileError, TaskLock, is_state_bookkeeping};

/// The value through which other crates reach what osq records about one change.
///
/// Implements: rust-storage/change-state
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeState {
    /// The change folder this value names.
    folder: PathBuf,
}

impl ChangeState {
    /// Names the change whose folder is called `change` in `project`.
    ///
    /// The folder is `openspec/changes/<change>`, or
    /// `openspec/changes/archive/<change>` when only that one is a folder.
    ///
    /// Implements: rust-storage/change-state
    #[must_use]
    pub fn new(project: &Path, change: &str) -> Self {
        let changes = project.join("openspec").join("changes");
        let active = changes.join(change);
        let archived = changes.join("archive").join(change);
        let folder = if active.is_dir() {
            active
        } else if archived.is_dir() {
            archived
        } else {
            active
        };
        Self { folder }
    }

    /// Names the change whose folder a listing or a reaction already gave.
    ///
    /// Implements: rust-storage/change-state
    #[must_use]
    pub fn at(folder: &Path) -> Self {
        Self {
            folder: folder.to_path_buf(),
        }
    }

    /// Gives whether the change's `.run/approved` marker exists.
    ///
    /// Implements: rust-storage/change-state
    #[must_use]
    pub fn is_approved(&self) -> bool {
        self.has(StateRecord::Approval)
    }

    /// The change folder this value names.
    fn folder(&self) -> &Path {
        &self.folder
    }
}
