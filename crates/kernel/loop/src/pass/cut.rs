//! One cut lane: build fresh features, run `approve --cut` once, report once.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};

use osq_core::Invocation;

use super::lane::panic_text;
use super::report::{LaneOutcome, LaneReport, Registry};
use crate::delivery::run_command;
use crate::wake::WakeSender;

/// Everything one cut lane thread needs, and nothing shared.
pub(crate) struct CutJob {
    /// The project root the command runs at.
    pub(crate) root: PathBuf,
    /// The function that builds this lane's own features.
    pub(crate) registry: Registry,
    /// The stacked approval's id: its folder's leading digits, or its name.
    pub(crate) id: String,
    /// The stacked approval folder's name.
    pub(crate) folder: String,
    /// The loop's report channel.
    pub(crate) sender: Sender<LaneReport>,
    /// The wake source's sender once the loop runs, for a finished cut.
    pub(crate) wake: Option<WakeSender>,
}

/// Starts one cut lane thread, named for its stacked folder.
///
/// # Errors
///
/// Returns the thread-spawn error when the operating system refuses it.
///
/// Implements: rust-loop/cut-starts
pub(crate) fn spawn(job: CutJob) -> std::io::Result<JoinHandle<()>> {
    let name = format!("osq-cut-{}", job.folder);
    thread::Builder::new().name(name).spawn(move || run(&job))
}

/// Runs a cut lane's body, catching a panic and sending exactly one report.
fn run(job: &CutJob) {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| execute(job)))
        .unwrap_or_else(|payload| LaneOutcome::Failed(panic_text(payload.as_ref())));
    let finished = matches!(outcome, LaneOutcome::Finished);
    let _ = job.sender.send(LaneReport {
        folder: job.folder.clone(),
        errors: Vec::new(),
        outcome,
    });
    if finished && let Some(wake) = &job.wake {
        wake.wake();
    }
}

/// Runs `approve <id> --cut` once and maps its result to a lane outcome.
fn execute(job: &CutJob) -> LaneOutcome {
    let features = (job.registry)();
    let invocation = Invocation::new(
        job.root.clone(),
        "approve",
        vec![job.id.clone(), "--cut".to_owned()],
    );
    match run_command(&features, &invocation).result {
        Ok(_) => LaneOutcome::Finished,
        Err(error) => LaneOutcome::Failed(error.to_string()),
    }
}
