//! Running the loop in a terminal or under the supervisor.

use osq_core::{FeatureError, Output};
use osq_kernel_loop::{Clock, LaneMode, Loop, LoopSetup, PassReport, SystemClock, Wake};
use osq_kernel_storage::{WatcherMode, read_watch_state};

use crate::feature::{Setup, refuse_live_record};
use crate::service::{
    BuildKey, append_watch_log, build_changed, build_key, pass_lines, remove_watch_record,
    write_watcher_record,
};

/// Why a loop run ended.
enum Stop {
    /// A new build replaced the running program.
    Build,
    /// The loop's supervisor is gone.
    SupervisorGone,
}

/// Runs the loop for the root until a new build or a gone supervisor.
///
/// A terminal run refuses a live record first. Every way out after the
/// watcher record was written removes it again.
pub(crate) fn run(setup: &Setup, mode: WatcherMode) -> Result<Output, FeatureError> {
    if mode == WatcherMode::Terminal {
        refuse_live_record(setup)?;
    }
    let pid = std::process::id();
    let clock = SystemClock;
    let start = build_key(&setup.program);
    write_watcher_record(&setup.dir, pid, mode, clock.now_ms())
        .map_err(|error| setup.failed(error.to_string()))?;
    let result = drive(setup, mode, &clock, start);
    let _ = remove_watch_record(&setup.dir, "watcher", pid);
    result
}

/// Runs the loop kernel's loop and turns its stop into the run's output.
fn drive(
    setup: &Setup,
    mode: WatcherMode,
    clock: &dyn Clock,
    start: Option<BuildKey>,
) -> Result<Output, FeatureError> {
    let mut wake = Wake::watching(&setup.root).map_err(|error| setup.failed(error.message))?;
    let mut loop_ = Loop::new(LoopSetup {
        root: setup.root.clone(),
        registry: setup.registry,
        lane_mode: LaneMode::UntilStopped,
    });
    let mut stop = Stop::Build;
    {
        let mut until = |report: &PassReport| {
            log_pass(setup, clock, report);
            if build_changed(start.as_ref(), build_key(&setup.program).as_ref()) {
                stop = Stop::Build;
                true
            } else if mode == WatcherMode::Background && !service_alive(setup) {
                stop = Stop::SupervisorGone;
                true
            } else {
                false
            }
        };
        loop_
            .run(&mut wake, clock, &mut until)
            .map_err(|error| setup.failed(error.to_string()))?;
    }
    match stop {
        Stop::Build => {
            let _ = append_watch_log(
                &setup.log,
                setup.config.watch.log_max_bytes,
                clock.now_ms(),
                "new osq build; the loop stops",
            );
            Ok(Output::with_code(
                "osq watch stops: a new osq build replaced the running one\n",
                75,
            ))
        }
        Stop::SupervisorGone => Ok(Output::text("osq watch stops: its supervisor is gone\n")),
    }
}

/// Appends a pass's lines to the log, failing nothing.
fn log_pass(setup: &Setup, clock: &dyn Clock, report: &PassReport) {
    let now = clock.now_ms();
    for line in pass_lines(report) {
        let _ = append_watch_log(&setup.log, setup.config.watch.log_max_bytes, now, &line);
    }
}

/// Whether the project still holds a live service record.
fn service_alive(setup: &Setup) -> bool {
    read_watch_state(&setup.root, &setup.home).service.is_some()
}
