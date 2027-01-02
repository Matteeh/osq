//! Reaping a change's running locks whose holder is gone or stale, then
//! stopping the recorded process groups whose task keeps no lock.
//!
//! Implements: rust-loop/lock-reaping
//! Implements: rust-loop/stray-groups

mod lock;
mod stray;

#[path = "pass/time.rs"]
#[allow(
    clippy::duplicate_mod,
    reason = "the pass's fixed-form UTC format is shared without a copy"
)]
mod time;

/// Keeps the shared clock module's helper reachable.
const _: fn() -> i64 = time::now_ms;

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use osq_core::event::DeadReason;
use osq_kernel_storage::ChangeState;

use crate::pass_input::PassError;

/// How to decide whether a running lock's holder is gone and how long a
/// stray group may run after its stop signal.
///
/// Implements: rust-loop/lock-reaping
/// Implements: rust-loop/stray-groups
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReapCheck<'a> {
    /// The folder that holds one folder per live pid.
    pub proc_root: &'a Path,
    /// This loop process's pid, which a live lane covers.
    pub own_pid: u32,
    /// Whether this loop has a live lane for the change.
    pub lane_live: bool,
    /// How old a lock may be before it is reaped as `timeout`.
    pub stale: Duration,
    /// How long a stray group may run after its stop signal.
    pub grace: Duration,
    /// The pass's time, in epoch milliseconds.
    pub now_ms: i64,
}

/// One running lock the loop reaped.
///
/// Implements: rust-loop/lock-reaping
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReapedLock {
    /// The change folder's name.
    pub folder: String,
    /// The task whose lock was reaped.
    pub task: String,
    /// Why the lock was reaped.
    pub reason: DeadReason,
    /// The pid the lock recorded, or zero when it did not read.
    pub pid: u32,
    /// When the run started, in epoch milliseconds.
    pub started_at: i64,
}

/// One recorded process group the loop stopped.
///
/// Implements: rust-loop/stray-groups
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoppedGroup {
    /// The change folder's name.
    pub folder: String,
    /// The task whose recorded group was stopped.
    pub task: String,
    /// The pid the record named.
    pub pid: u32,
    /// The process group the record named.
    pub pgid: u32,
}

/// What one change's reaping did.
///
/// Implements: rust-loop/lock-reaping
/// Implements: rust-loop/stray-groups
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeReap {
    /// The reaped locks, in name order.
    pub reaped: Vec<ReapedLock>,
    /// The stopped stray groups, in name order.
    pub stopped: Vec<StoppedGroup>,
    /// The tasks whose locks were left for adoption, in name order.
    pub adoptable: Vec<String>,
    /// The earliest deadline of the kept locks that no live lane holds.
    pub deadline_ms: Option<i64>,
}

/// Reaps a change folder's running locks whose holder is gone or stale, then
/// stops the recorded process groups whose task keeps no lock.
///
/// # Errors
///
/// Returns [`PassError::Io`] naming a lock, record or event file that cannot
/// be read or written.
///
/// Implements: rust-loop/lock-reaping
/// Implements: rust-loop/stray-groups
pub fn reap_change(change: &Path, check: &ReapCheck<'_>) -> Result<ChangeReap, PassError> {
    let folder = change
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let stale_ms = lock::stale_ms(check.stale);
    let state = ChangeState::at(change);
    let mut reaped = Vec::new();
    let mut kept = BTreeSet::new();
    let mut adoptable = Vec::new();
    let mut deadline_ms: Option<i64> = None;
    for lock in lock::read_locks(change)? {
        let reason = lock::reason(&lock, check);
        let adopted = matches!(reason, Some(DeadReason::Crashed)) && state.has_output(&lock.task);
        if adopted {
            adoptable.push(lock.task.clone());
        }
        if let Some(reason) = reason.filter(|_| !adopted) {
            let item = ReapedLock {
                folder: folder.clone(),
                task: lock.task.clone(),
                reason,
                pid: lock.pid,
                started_at: lock.started_at,
            };
            lock::append_event(change, &item, check.now_ms)?;
            reaped.push(item);
        } else {
            if !lock::held_by_live_lane(&lock, check) {
                let deadline = lock.started_at.saturating_add(stale_ms);
                deadline_ms = Some(deadline_ms.map_or(deadline, |earliest| earliest.min(deadline)));
            }
            kept.insert(lock.task);
        }
    }
    let stopped = stray::reap_strays(change, &folder, check, &kept, &adoptable)?;
    Ok(ChangeReap {
        reaped,
        stopped,
        adoptable,
        deadline_ms,
    })
}
