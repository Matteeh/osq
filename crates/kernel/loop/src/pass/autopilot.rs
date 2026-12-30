//! One autopilot lane: build fresh features, run `queue --autopilot` once,
//! report once.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};

use osq_core::Invocation;

use super::lane::panic_text;
use super::report::{LaneOutcome, LaneReport, Registry};
use crate::delivery::run_command;

/// The report folder name of the autopilot lane.
pub(crate) const FOLDER: &str = "autopilot";

/// Everything the autopilot lane thread needs, and nothing shared.
pub(crate) struct AutopilotJob {
    /// The project root the command runs at.
    pub(crate) root: PathBuf,
    /// The function that builds this lane's own features.
    pub(crate) registry: Registry,
    /// The loop's report channel.
    pub(crate) sender: Sender<LaneReport>,
}

/// Starts the autopilot lane thread, named `osq-autopilot`.
///
/// # Errors
///
/// Returns the thread-spawn error when the operating system refuses it.
///
/// Implements: rust-loop/autopilot-starts
pub(crate) fn spawn(job: AutopilotJob) -> std::io::Result<JoinHandle<()>> {
    thread::Builder::new()
        .name("osq-autopilot".to_owned())
        .spawn(move || run(&job))
}

/// Runs the autopilot lane's body, catching a panic and sending one report.
fn run(job: &AutopilotJob) {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| execute(job)))
        .unwrap_or_else(|payload| LaneOutcome::Failed(panic_text(payload.as_ref())));
    let _ = job.sender.send(LaneReport {
        folder: FOLDER.to_owned(),
        errors: Vec::new(),
        outcome,
    });
}

/// Runs `queue --autopilot` once and maps its result to a lane outcome.
fn execute(job: &AutopilotJob) -> LaneOutcome {
    let features = (job.registry)();
    let invocation = Invocation::new(job.root.clone(), "queue", vec!["--autopilot".to_owned()]);
    match run_command(&features, &invocation).result {
        Ok(_) => LaneOutcome::Finished,
        Err(error) => LaneOutcome::Failed(error.to_string()),
    }
}
