//! How delivery takes the change lock once per change.

use std::path::Path;
use std::sync::OnceLock;

use super::failure::ReactionFailure;
use crate::change_lock::{
    ChangeLock, ChangeLockError, HolderKind, LockHolder, LockOutcome, WhenBusy, take_change_lock,
};

/// The command holder this process records for every delivery it makes.
static COMMAND_HOLDER: OnceLock<LockHolder> = OnceLock::new();

/// The command holder delivery records, fixed for this process's deliveries.
fn command_holder() -> LockHolder {
    *COMMAND_HOLDER.get_or_init(|| LockHolder::now(HolderKind::Command))
}

/// What taking a change's lock for delivery gave.
pub(crate) enum DeliveryLock {
    /// The lock is held until the [`ChangeLock`] is dropped.
    Held(ChangeLock),
    /// Another handle holds the lock, or the change folder is gone because the
    /// change moved after delivery listed it, so delivery delivers nothing.
    Skipped,
    /// The lock could not be taken, with the failure to report.
    Failed(ReactionFailure),
}

/// Takes the change lock delivery holds while it delivers.
///
/// Implements: rust-loop/delivery-lock
pub(crate) fn take(change: &Path, name: &str) -> DeliveryLock {
    let holder = command_holder();
    match take_change_lock(change, name, &holder, WhenBusy::Skip) {
        Ok(LockOutcome::Held(lock)) => DeliveryLock::Held(lock),
        Ok(LockOutcome::Skipped) => DeliveryLock::Skipped,
        Err(_) if !change.exists() => DeliveryLock::Skipped,
        Err(error) => failed(name, &error),
    }
}

/// Builds the failure a lock step reports.
///
/// Implements: rust-loop/delivery-lock
fn failed(change: &str, error: &ChangeLockError) -> DeliveryLock {
    DeliveryLock::Failed(ReactionFailure::new(
        "delivery",
        "",
        change,
        format!(
            "delivery lock of {change} could not be taken: {}",
            error.message()
        ),
    ))
}
