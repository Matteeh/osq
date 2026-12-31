//! The `queue --autopilot` step: make and start planners for eligible queue items.

use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_config::{Config, autopilot_blocker, load_config};
use osq_kernel_storage::{
    AutopilotMarker, AutopilotStop, ChangeEntry, ChangeState, ItemApproval, Location,
    QueueApproval, item_approval, list_changes, read_autopilot_marker, read_autopilot_stop,
    read_plan_run, read_queue_approval, write_autopilot_marker, write_autopilot_stop,
};

use super::{QueueState, read_state_with, scan};
use crate::next::date::utc_timestamp;
use crate::{next, run};

/// The command name failures are reported with.
const COMMAND: &str = "queue";

/// The proc filesystem that tells whether a planner still runs.
const PROC_ROOT: &str = "/proc";

/// Runs `queue --autopilot` on `root` at `now_ms`, returning its lines.
///
/// # Errors
///
/// Returns `queue` for a config, stop or marker error, or the error of a
/// planner start.
///
/// Implements: rust-plan/autopilot-planner-starts
pub(crate) fn run_autopilot(
    root: &Path,
    now_ms: i64,
    program: Option<&Path>,
) -> Result<String, FeatureError> {
    let config = load_config(root).map_err(|error| failed(error.to_string()))?;
    if !config.autopilot.enabled {
        return Ok(line(
            "Autopilot is off; set enabled under [autopilot] in osq.toml to run the queue",
        ));
    }
    if let Some(reason) = autopilot_blocker(&config) {
        return Ok(line(&format!("Autopilot starts nothing: {reason}")));
    }
    if let Some(stop) = read_autopilot_stop(root) {
        return Ok(line(&format!(
            "Autopilot is stopped: {} \u{2014} {}",
            stop.reason, stop.command
        )));
    }
    if !root.join("openspec").join("queue.md").exists() {
        return Ok(String::new());
    }
    let at = utc_timestamp(now_ms);
    let state = match read_state(root) {
        Ok(state) => state,
        Err(error) => return stopped_queue(root, &at, &error),
    };
    let Some(approval) = read_queue_approval(root) else {
        return Ok(String::new());
    };
    let mut step = Step {
        root,
        now_ms,
        at: &at,
        program,
        slots: free_slots(root, &config),
        lines: String::new(),
    };
    step.finish_unstarted()?;
    step.plan_items(&approval, &state)?;
    Ok(step.lines)
}

/// One autopilot step's state while it starts planners.
struct Step<'a> {
    /// The project root.
    root: &'a Path,
    /// The feature's clock, in epoch milliseconds.
    now_ms: i64,
    /// The clock written as `toISOString()` writes it.
    at: &'a str,
    /// The program a detached planner starts, or none for this executable.
    program: Option<&'a Path>,
    /// The planner slots left to start.
    slots: u32,
    /// The output lines, each followed by a newline.
    lines: String,
}

impl Step<'_> {
    /// Starts the planner of each marked change whose planner never started.
    ///
    /// Implements: rust-plan/autopilot-planner-starts
    fn finish_unstarted(&mut self) -> Result<(), FeatureError> {
        for entry in active_entries(self.root) {
            if self.slots == 0 {
                break;
            }
            if let Some(marker) = read_autopilot_marker(&entry.path)
                && marker.planner_started_at.is_none()
                && !ChangeState::at(&entry.path).is_approved()
            {
                self.start(&entry.folder)?;
                self.slots -= 1;
            }
        }
        Ok(())
    }

    /// Makes and starts a change for each eligible, approved queue item.
    ///
    /// Implements: rust-plan/autopilot-planner-starts
    fn plan_items(
        &mut self,
        approval: &QueueApproval,
        state: &QueueState,
    ) -> Result<(), FeatureError> {
        for (item, row) in state.items.iter().zip(&state.rows) {
            if self.slots == 0 {
                break;
            }
            if row.state != "unplanned" {
                continue;
            }
            if !row.unmet.is_empty() {
                continue;
            }
            if item_approval(Some(approval), &item.slug, &item.hash) != ItemApproval::Approved {
                continue;
            }
            let Ok(created) = next::create(self.root, self.now_ms, Some(&item.slug), false, false)
            else {
                continue;
            };
            let marker = AutopilotMarker {
                item: item.slug.clone(),
                queue_approval: approval.hash.clone(),
                created_at: self.at.to_owned(),
                planner_started_at: None,
                approved_at: None,
            };
            write_autopilot_marker(&created.change, &marker)
                .map_err(|error| failed(error.to_string()))?;
            self.start(&created.folder)?;
            self.slots -= 1;
        }
        Ok(())
    }

    /// Starts `folder`'s planner and records its start in the marker.
    ///
    /// Implements: rust-plan/autopilot-planner-starts
    fn start(&mut self, folder: &str) -> Result<(), FeatureError> {
        run::start(self.root, folder, None, self.now_ms, self.program)?;
        let change = self.root.join("openspec").join("changes").join(folder);
        let mut marker = read_autopilot_marker(&change)
            .ok_or_else(|| failed(format!("{folder} has no autopilot marker")))?;
        marker.planner_started_at = Some(self.at.to_owned());
        write_autopilot_marker(&change, &marker).map_err(|error| failed(error.to_string()))?;
        self.lines
            .push_str(&line(&format!("Autopilot started a planner for {folder}")));
        Ok(())
    }
}

/// Reads the queue file and its items' states as `queue` does.
///
/// Implements: rust-plan/autopilot-planner-starts
fn read_state(root: &Path) -> Result<QueueState, FeatureError> {
    let scan = scan(root, COMMAND)?;
    read_state_with(root, COMMAND, &scan)
}

/// Writes autopilot's stop record for an unreadable queue and gives its line.
///
/// Implements: rust-plan/autopilot-planner-starts
fn stopped_queue(root: &Path, at: &str, error: &FeatureError) -> Result<String, FeatureError> {
    let stop = AutopilotStop {
        reason: "queue_unreadable".to_owned(),
        item: String::new(),
        change: None,
        command: "osq queue approve".to_owned(),
        at: at.to_owned(),
        detail: Some(message(error)),
    };
    write_autopilot_stop(root, &stop).map_err(|io| failed(io.to_string()))?;
    Ok(line(
        "Autopilot stopped: queue_unreadable \u{2014} osq queue approve",
    ))
}

/// The message a `FeatureError` carries, for a stop record's detail.
///
/// Implements: rust-plan/autopilot-planner-starts
fn message(error: &FeatureError) -> String {
    match error {
        FeatureError::Failed { message, .. } => message.clone(),
        other => other.to_string(),
    }
}

/// The planner slots left after the checkout's live marked planners.
///
/// Implements: rust-plan/autopilot-planner-starts
fn free_slots(root: &Path, config: &Config) -> u32 {
    let live = active_entries(root)
        .iter()
        .filter(|entry| read_autopilot_marker(&entry.path).is_some())
        .filter(|entry| read_plan_run(&entry.path, Path::new(PROC_ROOT)).is_some())
        .count();
    let live = u32::try_from(live).unwrap_or(u32::MAX);
    config.autopilot.max_planners.saturating_sub(live)
}

/// The checkout's active change folders, in name order.
///
/// Implements: rust-plan/autopilot-planner-starts
fn active_entries(root: &Path) -> Vec<ChangeEntry> {
    let mut entries: Vec<ChangeEntry> = list_changes(root)
        .into_iter()
        .filter(|entry| entry.location == Location::Active)
        .collect();
    entries.sort_by(|left, right| left.folder.cmp(&right.folder));
    entries
}

/// One step line followed by a newline.
///
/// Implements: rust-plan/autopilot-planner-starts
fn line(text: &str) -> String {
    format!("{text}\n")
}

/// Builds the `queue` command's failure error.
///
/// Implements: rust-plan/autopilot-planner-starts
fn failed(error: impl std::fmt::Display) -> FeatureError {
    FeatureError::failed(COMMAND, error.to_string())
}
