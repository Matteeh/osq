//! The live planner and usage pause records an active change's next step reads.

use std::path::Path;

use osq_core::event::AutoSteerOutcome;
use osq_kernel_storage::{read_plan_run, read_usage_pause, timestamp_ms};

use crate::clock;

/// The planner start and pause end of one change, written for people.
pub(crate) struct Records {
    /// When a live planner started, as `YYYY-MM-DD HH:MM UTC`.
    pub(crate) planning_since: Option<String>,
    /// When a usage pause ends, as `YYYY-MM-DD HH:MM UTC`.
    pub(crate) paused_until: Option<String>,
}

/// Reads a change folder's live planner and holding pause records.
pub(crate) fn read(folder: &Path) -> Records {
    Records {
        planning_since: planning_since(folder),
        paused_until: paused_until(folder),
    }
}

/// When a live planner started, or `None` without a running record.
fn planning_since(folder: &Path) -> Option<String> {
    let record = read_plan_run(folder, Path::new("/proc"))?;
    if record.outcome != AutoSteerOutcome::Running {
        return None;
    }
    let at = timestamp_ms(&record.at)?;
    Some(clock::minute(at))
}

/// When a usage pause ends, or `None` without one that still holds.
fn paused_until(folder: &Path) -> Option<String> {
    let pause = read_usage_pause(folder)?;
    let until = pause.ends_after(clock::now_ms())?;
    Some(clock::minute(until))
}
