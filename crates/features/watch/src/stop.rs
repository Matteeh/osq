//! The background stop mode: stopping the supervisor and its loop, never a
//! task.

use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use osq_core::{FeatureError, Output};
use osq_kernel_harnesses::{ProcessRecord, process_record_alive, stop_process_group};
use osq_kernel_storage::read_watch_state;

use crate::feature::Setup;
use crate::service::remove_watch_record;

/// Where the process table is read from.
const PROC_ROOT: &str = "/proc";

/// The pause between two checks of the supervisor's process.
const CHECK: Duration = Duration::from_millis(50);

/// The record name the stop removes.
const SERVICE: &str = "service";

/// Runs the stop mode: removes the service record, then ends the service.
///
/// A service that ends within its configured wait gives the stopped line.
/// One that does not is stopped as a process group with the configured kill
/// grace and gives the signal line. A task runs in its own group, so neither
/// way reaches it.
///
/// # Errors
///
/// Returns `Failed` when the service record cannot be removed.
///
/// Implements: rust-watch/background-stop
pub(crate) fn run(setup: &Setup) -> Result<Output, FeatureError> {
    let Some(service) = read_watch_state(&setup.root, &setup.home).service else {
        return Ok(Output::text("osq watch is not running in the background\n"));
    };
    let Ok(pid) = u32::try_from(service.pid) else {
        return Ok(Output::text("osq watch is not running in the background\n"));
    };
    remove_watch_record(&setup.dir, SERVICE, pid)
        .map_err(|error| setup.failed(error.to_string()))?;
    let record = ProcessRecord {
        pid,
        pgid: pid,
        start_ticks: None,
    };
    if ended_within(&record, setup.config.watch.stop_wait) {
        return Ok(Output::text(format!("osq watch stopped (pid {pid})\n")));
    }
    let _ = stop_process_group(
        Path::new(PROC_ROOT),
        &record,
        setup.config.timeouts.harness_kill_grace,
    );
    Ok(Output::text(format!(
        "osq watch did not stop within {}s and was stopped by signal (pid {pid})\n",
        setup.config.watch.stop_wait.as_secs()
    )))
}

/// Whether the recorded process ends within `wait`, checked every 50
/// milliseconds.
pub(crate) fn ended_within(record: &ProcessRecord, wait: Duration) -> bool {
    let deadline = Instant::now() + wait;
    loop {
        if !process_record_alive(Path::new(PROC_ROOT), record) {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        sleep(CHECK.min(deadline - now));
    }
}
