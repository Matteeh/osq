//! The loop: schedules work and calls the hooks that features register; the watcher of the TypeScript version.
//!
//! A kernel crate depends only on core and other kernel crates (ADR 022).

mod active;
mod change_lock;
mod delivery;
mod land;
mod news;
mod pass;
mod pass_input;
mod reap;
mod wake;
mod worktrees;

pub use active::{ActiveChange, ActiveSchedule, ActiveState, LoopError, active_schedule};
pub use change_lock::{
    ChangeLock, ChangeLockError, HolderKind, LockHolder, LockOutcome, WhenBusy, take_change_lock,
};
pub use delivery::{CommandRun, OperationRun, ReactionFailure, run_command, run_operation};
pub use land::{ArchivedChange, land_candidates};
pub use news::{ChangeNews, NewsStop, NewsTiming};
pub use pass::{
    Clock, LaneError, LaneMode, LaneOutcome, LaneReport, Loop, LoopSetup, PassReport, PassStep,
    Registry, SystemClock, wake_after,
};
pub use pass_input::{
    Conflict, HeldPause, Holds, PassChange, PassChanges, PassError, find_conflicts, pass_changes,
    read_holds,
};
pub use reap::{ChangeReap, ReapCheck, ReapedLock, StoppedGroup, reap_change};
pub use wake::{Wake, WakeError, WakeSender, Woke};
pub use worktrees::{WorktreeOutcome, WorktreeRebuild, rebuild_worktrees};
