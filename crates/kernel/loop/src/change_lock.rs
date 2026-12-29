//! The one lock every writer of a change takes, with the holder it records.
//!
//! ADR 031 section 3 says a change has one writer at a time: first come, first
//! served, a record of who holds it, and a busy lock the loop skips.

mod record;
mod refusal;
mod take;

use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use osq_kernel_config::Timeouts;
use osq_kernel_storage::ChangeLockFile;

pub use take::take_change_lock;

/// Who holds a change lock.
///
/// Implements: rust-loop/change-lock-holder-record
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HolderKind {
    /// A task executor holds the lock.
    Task,
    /// A task's verify holds the lock.
    Verify,
    /// A command holds the lock.
    Command,
}

impl HolderKind {
    /// The word the holder record and refusal texts use for this kind.
    ///
    /// Implements: rust-loop/change-lock-holder-record
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Task => "task",
            Self::Verify => "verify",
            Self::Command => "command",
        }
    }
}

impl fmt::Display for HolderKind {
    /// Writes the kind as its record word.
    ///
    /// Implements: rust-loop/change-lock-refusal
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// One writer's hold on a change lock.
///
/// Implements: rust-loop/change-lock-holder-record
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockHolder {
    /// What kind of writer holds the lock.
    pub kind: HolderKind,
    /// The holding process's id.
    pub pid: u32,
    /// The Unix time in whole seconds when the hold began.
    pub since: u64,
}

impl LockHolder {
    /// Builds a holder from its kind, pid and starting time.
    ///
    /// Implements: rust-loop/change-lock-holder-record
    #[must_use]
    pub fn new(kind: HolderKind, pid: u32, since: u64) -> Self {
        Self { kind, pid, since }
    }

    /// Builds a holder for this process, starting now.
    ///
    /// Implements: rust-loop/change-lock-holder-record
    #[must_use]
    pub fn now(kind: HolderKind) -> Self {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self::new(kind, std::process::id(), since)
    }
}

/// How a writer acts when another handle holds the lock.
///
/// Implements: rust-loop/change-lock
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhenBusy {
    /// Leave at once, whatever the record says.
    Skip,
    /// Retry a command's lock until it is free or the wait has passed.
    Wait {
        /// How long to wait since the first try.
        wait: Duration,
        /// How long to sleep between tries.
        retry: Duration,
    },
}

impl WhenBusy {
    /// Gives the wait a command uses, with config's wait and retry.
    ///
    /// Implements: rust-loop/change-lock
    #[must_use]
    pub fn for_command(timeouts: &Timeouts) -> Self {
        Self::Wait {
            wait: timeouts.change_lock_wait,
            retry: timeouts.change_lock_retry,
        }
    }
}

/// What taking a change lock gave.
///
/// Implements: rust-loop/change-lock
#[derive(Debug)]
pub enum LockOutcome {
    /// The lock is held until the [`ChangeLock`] is dropped.
    Held(ChangeLock),
    /// Another handle holds the lock.
    Skipped,
}

/// A held change lock, freed when it is dropped.
///
/// Implements: rust-loop/change-lock
#[derive(Debug)]
pub struct ChangeLock {
    /// The open lock file; dropping it releases the lock.
    _file: ChangeLockFile,
}

impl ChangeLock {
    /// Keeps the open lock file alive for as long as the lock is held.
    ///
    /// Implements: rust-loop/change-lock
    pub(crate) fn new(file: ChangeLockFile) -> Self {
        Self { _file: file }
    }
}

/// Why a change lock could not be taken.
///
/// Implements: rust-loop/change-lock-refusal
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeLockError {
    /// Another writer holds the lock.
    Busy {
        /// The change folder's name.
        change: String,
        /// The holder read from the lock, or nothing when it could not be read.
        holder: Option<LockHolder>,
        /// How long the holder has held the lock, or nothing without a holder.
        age: Option<Duration>,
    },
    /// The lock file could not be opened, locked, read or written.
    Io {
        /// The change folder's name.
        change: String,
        /// The error's display text.
        message: String,
    },
}

impl ChangeLockError {
    /// Builds the refusal of a lock another writer holds.
    ///
    /// Implements: rust-loop/change-lock-refusal
    pub(crate) fn busy(change: &str, asker: &LockHolder, holder: Option<&LockHolder>) -> Self {
        let age =
            holder.map(|holder| Duration::from_secs(asker.since.saturating_sub(holder.since)));
        Self::Busy {
            change: change.to_owned(),
            holder: holder.copied(),
            age,
        }
    }

    /// Builds the failure of an IO step on the lock file.
    ///
    /// Implements: rust-loop/change-lock
    pub(crate) fn io(change: &str, error: &std::io::Error) -> Self {
        Self::Io {
            change: change.to_owned(),
            message: error.to_string(),
        }
    }

    /// The IO error's display text, for delivery's unchanged failure message.
    ///
    /// Implements: rust-loop/delivery-lock
    pub(crate) fn message(&self) -> String {
        match self {
            Self::Io { message, .. } => message.clone(),
            Self::Busy { .. } => self.to_string(),
        }
    }
}

impl std::error::Error for ChangeLockError {}
