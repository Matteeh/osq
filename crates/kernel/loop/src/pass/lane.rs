//! One lane thread: build fresh features, run the change's commands, report once.

use std::any::Any;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};

use osq_core::Invocation;
use osq_kernel_config::load_config;

use super::report::{LaneError, LaneMode, LaneOutcome, LaneReport, Registry};
use super::time::now_ms;
use crate::delivery::run_command;
use crate::pass_input::{PassChange, pass_changes, read_holds};

/// Everything one lane thread needs, and nothing shared.
pub(crate) struct LaneJob {
    /// The project root the commands run at.
    pub(crate) root: PathBuf,
    /// The function that builds this lane's own features.
    pub(crate) registry: Registry,
    /// The change's id.
    pub(crate) id: String,
    /// The change folder's name.
    pub(crate) folder: String,
    /// How many commands the lane runs.
    pub(crate) mode: LaneMode,
    /// The first task the schedule gave the lane, if any.
    pub(crate) first_task: Option<String>,
    /// The loop's report channel.
    pub(crate) sender: Sender<LaneReport>,
}

/// Starts one lane thread, named for its change.
///
/// # Errors
///
/// Returns the thread-spawn error when the operating system refuses it.
///
/// Implements: rust-loop/lanes
pub(crate) fn spawn(job: LaneJob) -> std::io::Result<JoinHandle<()>> {
    let name = format!("osq-lane-{}", job.folder);
    thread::Builder::new().name(name).spawn(move || run(&job))
}

/// Runs a lane's body, catching a panic and sending exactly one report.
fn run(job: &LaneJob) {
    let mut errors = Vec::new();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        job.execute(&mut errors);
    }))
    .map_or_else(
        |payload| LaneOutcome::Failed(panic_text(payload.as_ref())),
        |()| LaneOutcome::Finished,
    );
    let _ = job.sender.send(LaneReport {
        folder: job.folder.clone(),
        errors,
        outcome,
    });
}

/// Reads the panic's text, or `lane panicked` without one.
pub(crate) fn panic_text(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "lane panicked".to_owned())
}

impl LaneJob {
    /// Runs the change's commands, one at a time, as its mode says.
    ///
    /// Implements: rust-loop/lanes
    fn execute(&self, errors: &mut Vec<LaneError>) {
        let features = (self.registry)();
        let Some(mut task) = self.first_task.clone().or_else(|| self.next_task()) else {
            return;
        };
        loop {
            let invocation = Invocation::new(
                self.root.clone(),
                "run",
                vec![self.id.clone(), task.clone()],
            );
            if let Err(error) = run_command(&features, &invocation).result {
                errors.push(LaneError {
                    task: task.clone(),
                    message: error.to_string(),
                });
            }
            if self.mode == LaneMode::OneTask {
                return;
            }
            let Some(next) = self.next_task_after(&task) else {
                return;
            };
            task = next;
        }
    }

    /// The change's next task, read from the changes the root holds.
    fn next_task(&self) -> Option<String> {
        next_task_in(&self.changes()?, &self.folder)
    }

    /// The next task after one command, or none when the lane stops.
    fn next_task_after(&self, just_run: &str) -> Option<String> {
        let changes = self.changes()?;
        if read_holds(&self.root, &changes, now_ms()).starts_held() {
            return None;
        }
        let next = next_task_in(&changes, &self.folder)?;
        (next != just_run).then_some(next)
    }

    /// Reads every active change of the root.
    fn changes(&self) -> Option<Vec<PassChange>> {
        let config = load_config(&self.root).ok()?;
        Some(pass_changes(&self.root, &config).ok()?.changes)
    }
}

/// Finds one change's next task in a list of active changes.
fn next_task_in(changes: &[PassChange], folder: &str) -> Option<String> {
    changes
        .iter()
        .find(|change| change.folder == folder)?
        .next_task
        .clone()
}
