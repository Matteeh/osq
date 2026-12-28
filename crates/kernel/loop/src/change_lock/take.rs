//! Taking the change lock: the file IO and the wait or skip when it is busy.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use super::record;
use super::{ChangeLock, ChangeLockError, LockHolder, LockOutcome, WhenBusy};

/// The ignore rules osq writes into a change's `.run` folder.
const RUN_GITIGNORE: &str = "/.gitignore\n/delivery.lock\n/delivered/\n.*.tmp\n";

/// What one busy try decides next.
enum BusyStep {
    /// Leave at once.
    Skip,
    /// Refuse with this error.
    Refuse(ChangeLockError),
    /// Sleep this long and try again.
    Retry(Duration),
}

/// Takes the one lock every writer of a change takes.
///
/// # Errors
///
/// Returns [`ChangeLockError::Busy`] when the lock stays held, and
/// [`ChangeLockError::Io`] when the lock file cannot be opened, locked, read
/// or written.
///
/// Implements: rust-loop/change-lock
/// Implements: rust-loop/bookkeeping-out-of-git
pub fn take_change_lock(
    change: &Path,
    name: &str,
    holder: &LockHolder,
    when_busy: WhenBusy,
) -> Result<LockOutcome, ChangeLockError> {
    let run = change.join(".run");
    fs::create_dir_all(&run).map_err(|error| ChangeLockError::io(name, &error))?;
    ensure_ignored(&run, name)?;
    let mut file =
        open(&run.join("delivery.lock")).map_err(|error| ChangeLockError::io(name, &error))?;
    let first_try = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => {
                replace(&mut file, name, holder)?;
                return Ok(LockOutcome::Held(ChangeLock::new(file)));
            }
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(error)) => {
                return Err(ChangeLockError::io(name, &error));
            }
        }
        let record = record::read(&mut file);
        match busy(
            name,
            holder,
            record.as_ref(),
            when_busy,
            first_try.elapsed(),
        ) {
            BusyStep::Skip => return Ok(LockOutcome::Skipped),
            BusyStep::Refuse(error) => return Err(error),
            BusyStep::Retry(retry) => thread::sleep(retry),
        }
    }
}

/// Writes the change's `.run/.gitignore` when it is missing.
///
/// Implements: rust-loop/bookkeeping-out-of-git
fn ensure_ignored(run: &Path, name: &str) -> Result<(), ChangeLockError> {
    let path = run.join(".gitignore");
    if path.exists() {
        return Ok(());
    }
    fs::write(path, RUN_GITIGNORE).map_err(|error| ChangeLockError::io(name, &error))
}

/// Opens the lock file, creating it and never truncating it.
///
/// Implements: rust-loop/change-lock
fn open(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
}

/// Replaces the held file's text with the holder record.
///
/// Implements: rust-loop/change-lock
fn replace(file: &mut File, name: &str, holder: &LockHolder) -> Result<(), ChangeLockError> {
    let text = record::text(holder);
    file.set_len(0)
        .map_err(|error| ChangeLockError::io(name, &error))?;
    file.seek(SeekFrom::Start(0))
        .map_err(|error| ChangeLockError::io(name, &error))?;
    file.write_all(text.as_bytes())
        .map_err(|error| ChangeLockError::io(name, &error))
}

/// Decides what a busy lock does by its record and the mode.
///
/// Implements: rust-loop/change-lock
fn busy(
    name: &str,
    asker: &LockHolder,
    holder: Option<&LockHolder>,
    when_busy: WhenBusy,
    elapsed: Duration,
) -> BusyStep {
    match when_busy {
        WhenBusy::Skip => BusyStep::Skip,
        WhenBusy::Wait { wait, retry } => {
            let urgent = holder.is_some_and(|holder| holder.kind != super::HolderKind::Command);
            if urgent {
                return BusyStep::Refuse(ChangeLockError::busy(name, asker, holder));
            }
            if elapsed >= wait {
                BusyStep::Refuse(ChangeLockError::busy(name, asker, holder))
            } else {
                BusyStep::Retry(retry)
            }
        }
    }
}
