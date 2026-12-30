//! The log lines of one loop pass.

use osq_kernel_loop::{LaneOutcome, PassReport};

/// Gives the log lines of one loop pass, and none for a quiet pass.
///
/// The lines come in this order: the lanes, the reaped locks, the stopped
/// stray groups, the rebuilt worktrees, the started folders, the delivery
/// failures and the warnings. Conflicts, holds and busy changes give no
/// line, since a pass reports them again every time while they last.
///
/// Implements: rust-watch/pass-lines
#[must_use]
pub fn pass_lines(report: &PassReport) -> Vec<String> {
    let mut lines = Vec::new();
    for lane in &report.lanes {
        let folder = &lane.folder;
        for error in &lane.errors {
            lines.push(format!("{folder} task {}: {}", error.task, error.message));
        }
        lines.push(match &lane.outcome {
            LaneOutcome::Finished => format!("lane finished: {folder}"),
            LaneOutcome::Failed(message) => format!("lane failed: {folder}: {message}"),
        });
    }
    for reaped in &report.reaped {
        let (folder, task, reason) = (&reaped.folder, &reaped.task, reaped.reason.as_str());
        lines.push(format!("reaped lock: {folder} task {task} ({reason})"));
    }
    for stopped in &report.stopped {
        let (pgid, folder, task) = (stopped.pgid, &stopped.folder, &stopped.task);
        lines.push(format!("stopped stray group {pgid}: {folder} task {task}"));
    }
    for worktree in &report.worktrees {
        lines.push(worktree.to_string());
    }
    for started in &report.started {
        lines.push(format!("started: {started}"));
    }
    for failure in &report.failures {
        lines.push(failure.to_string());
    }
    lines.extend(report.warnings.iter().cloned());
    lines
}
