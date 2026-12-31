//! Taking the change lock: the lock file and the wait or skip when it is busy.

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use osq_kernel_storage::ChangeState;

use super::record;
use super::{ChangeLock, ChangeLockError, LockHolder, LockOutcome, WhenBusy};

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
/// It never creates the change folder.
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
    let state = ChangeState::at(change);
    let mut file = state
        .open_lock()
        .map_err(|error| ChangeLockError::io(name, &error))?;
    let first_try = Instant::now();
    loop {
        match file.try_hold(&record::text(holder)) {
            Ok(true) => return Ok(LockOutcome::Held(ChangeLock::new(file))),
            Ok(false) => {}
            Err(error) => return Err(ChangeLockError::io(name, &error)),
        }
        let record = file.holder().and_then(|text| record::parse(&text));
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
