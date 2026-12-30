//! One land lane: build fresh features, run `land` once, report once.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};

use osq_core::Invocation;

use super::lane::panic_text;
use super::report::{LaneOutcome, LaneReport, Registry};
use crate::delivery::run_command;

/// Everything one land lane thread needs, and nothing shared.
pub(crate) struct LandJob {
    /// The project root the command runs at.
    pub(crate) root: PathBuf,
    /// The function that builds this lane's own features.
    pub(crate) registry: Registry,
    /// The archived change's id.
    pub(crate) id: String,
    /// The archived change folder's name.
    pub(crate) folder: String,
    /// The loop's report channel.
    pub(crate) sender: Sender<LaneReport>,
}

/// Starts one land lane thread, named for its change folder.
///
/// # Errors
///
/// Returns the thread-spawn error when the operating system refuses it.
///
/// Implements: rust-loop/land-starts
pub(crate) fn spawn(job: LandJob) -> std::io::Result<JoinHandle<()>> {
    let name = format!("osq-land-{}", job.folder);
    thread::Builder::new().name(name).spawn(move || run(&job))
}

/// Runs a land lane's body, catching a panic and sending exactly one report.
fn run(job: &LandJob) {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| execute(job)))
        .unwrap_or_else(|payload| LaneOutcome::Failed(panic_text(payload.as_ref())));
    let _ = job.sender.send(LaneReport {
        folder: job.folder.clone(),
        errors: Vec::new(),
        outcome,
    });
}

/// Runs the `land` command once and maps its result to a lane outcome.
fn execute(job: &LandJob) -> LaneOutcome {
    let features = (job.registry)();
    let invocation = Invocation::new(job.root.clone(), "land", vec![job.id.clone()]);
    match run_command(&features, &invocation).result {
        Ok(_) => LaneOutcome::Finished,
        Err(error) => LaneOutcome::Failed(error.to_string()),
    }
}
