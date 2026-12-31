//! The pass's public values: its steps, its report and its lane outcomes.

use std::path::PathBuf;
use std::time::Duration;

use osq_core::Feature;

use crate::delivery::ReactionFailure;
use crate::pass_input::{Conflict, Holds};
use crate::reap::{ReapedLock, StoppedGroup};
use crate::worktrees::WorktreeRebuild;

/// The function a loop calls to build a fresh set of features.
///
/// Implements: rust-loop/lanes
pub type Registry = fn() -> Vec<Box<dyn Feature>>;

/// How many commands a lane runs.
///
/// Implements: rust-loop/lanes
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneMode {
    /// Run one command and stop.
    OneTask,
    /// Run task after task until the change waits or its next task stays.
    UntilStopped,
}

/// What one lane's commands gave.
///
/// Implements: rust-loop/lanes
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaneOutcome {
    /// The lane's commands returned.
    Finished,
    /// The lane panicked with this message.
    Failed(String),
}

/// One command error a lane reports.
///
/// Implements: rust-loop/lanes
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaneError {
    /// The task whose command gave the error.
    pub task: String,
    /// The error's display text.
    pub message: String,
}

/// One lane's report to the loop.
///
/// Implements: rust-loop/lanes
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaneReport {
    /// The change folder's name.
    pub folder: String,
    /// The errors its run commands gave, in order.
    pub errors: Vec<LaneError>,
    /// What the lane's commands gave.
    pub outcome: LaneOutcome,
}

/// The steps a pass runs, in order.
///
/// Implements: rust-loop/loop-pass
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassStep {
    /// Take lane reports and record failed lanes.
    Housekeeping,
    /// Read the holds.
    Holds,
    /// Start a lane for each change that may run.
    Schedule,
    /// Deliver new events.
    Deliver,
}

/// What one pass did.
///
/// Implements: rust-loop/loop-pass
/// Implements: rust-loop/lock-reaping
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassReport {
    /// The steps run, in order.
    pub steps: Vec<PassStep>,
    /// The conditions that hold starts.
    pub holds: Holds,
    /// The conflicts trial merges found.
    pub conflicts: Vec<Conflict>,
    /// The folders whose lanes started.
    pub started: Vec<String>,
    /// The folders a held change lock left for a later pass.
    pub busy: Vec<String>,
    /// The lane reports taken in housekeeping.
    pub lanes: Vec<LaneReport>,
    /// The locks reaped in housekeeping, in listing order.
    pub reaped: Vec<ReapedLock>,
    /// The stray groups stopped in housekeeping, in listing order.
    pub stopped: Vec<StoppedGroup>,
    /// The missing worktrees rebuilt in housekeeping, as this pass reports
    /// them once per loop run.
    pub worktrees: Vec<WorktreeRebuild>,
    /// Delivery failures, in the order they happened.
    pub failures: Vec<ReactionFailure>,
    /// Delivery warnings, in the order they happened.
    pub warnings: Vec<String>,
    /// How long the loop sleeps at most between passes.
    pub poll: Duration,
    /// The earliest deadline the pass knows, in epoch milliseconds.
    pub deadline_ms: Option<i64>,
    /// The watched state folder of each running or newly started change.
    pub runs: Vec<PathBuf>,
}

/// The project root, registry and lane mode a loop runs with.
///
/// Implements: rust-loop/loop-pass
#[derive(Clone, Debug)]
pub struct LoopSetup {
    /// The project root lanes and delivery work in.
    pub root: PathBuf,
    /// The function each lane and delivery calls for features.
    pub registry: Registry,
    /// How many commands each lane runs.
    pub lane_mode: LaneMode,
}
