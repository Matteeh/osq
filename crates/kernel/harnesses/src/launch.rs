//! Launch choices shared by the harness adapters.
//!
//! A request's `output` and `adopt` pick a detached or an adopted run; the
//! rest share a piped run and the texts a stop gives.

use std::path::Path;
use std::time::Duration;

use osq_kernel_runners::{StartError, StartRequest};

use crate::process::{
    FollowLimits, ProcessError, ProcessFiles, ProcessOutcome, ProcessSpec, ProcessWatch,
    follow_process, run_process_detached, run_process_watched,
};

/// The error text used when a task run times out.
pub(crate) const TIMEOUT_ERROR: &str = "Task execution timed out";

/// The error text used when an adopted start names no files or record.
const ADOPT_ERROR: &str = "cannot adopt without output files and a process record";

/// Checks that an adopted start names both output files and a record.
pub(crate) fn check_adoption(request: &StartRequest) -> Result<(), StartError> {
    if request.adopt && (request.output.is_none() || request.record.is_none()) {
        return Err(StartError {
            message: ADOPT_ERROR.to_owned(),
        });
    }
    Ok(())
}

/// Names the error a stalled start gives, with the stall in whole seconds.
pub(crate) fn stall_error(stall: Duration) -> String {
    format!("stalled: no output for {} seconds", stall.as_secs())
}

/// Runs one start through the path the request's output and adopt pick.
pub(crate) fn run_launch(
    spec: &ProcessSpec,
    request: &StartRequest,
    record: Option<&Path>,
    output_poll: Duration,
    on_line: &mut dyn FnMut(&str),
) -> Result<ProcessOutcome, ProcessError> {
    let watch = ProcessWatch {
        stall: request.stall,
        record: record.map(Path::to_path_buf),
    };
    if request.adopt {
        let output = request
            .output
            .as_deref()
            .expect("adopt was checked to name output files");
        let record = record.expect("adopt was checked to name a record");
        let files = ProcessFiles::at(output);
        let limits = FollowLimits {
            timeout: request.timeout,
            stall: request.stall,
            kill_grace: spec.kill_grace,
            poll: output_poll,
        };
        Ok(follow_process(&files, record, &limits, on_line))
    } else if let Some(output) = &request.output {
        let files = ProcessFiles::at(output);
        run_process_detached(spec, &files, &watch, output_poll, on_line)
    } else {
        run_process_watched(spec, &watch, on_line)
    }
}
