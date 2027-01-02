//! The server modes: start the server and its loop, stop them, and keep the
//! server running under a supervisor.

use std::fmt::Write;
use std::net::TcpListener;

use osq_core::{FeatureError, Output};
use osq_kernel_harnesses::ProcessRecord;
use osq_kernel_loop::{Clock, SystemClock};
use osq_kernel_storage::{ServerRecord, read_server_record, read_watch_state};

use crate::feature::Setup;
use crate::service::{remove_watch_record, write_server_record};
use crate::supervise::{self, Target};
use crate::{start, stop};

/// Runs the server supervisor mode: writes its record and keeps the server.
///
/// # Errors
///
/// Returns `Failed` when the server record cannot be written or the log
/// cannot be appended to.
///
/// Implements: rust-watch/server-supervisor
pub(crate) fn supervisor(setup: &Setup) -> Result<Output, FeatureError> {
    let pid = std::process::id();
    let clock = SystemClock;
    let log = server_log(setup);
    let url = url(setup);
    write_server_record(&setup.dir, pid, clock.now_ms(), &log, &url)
        .map_err(|error| setup.failed(error.to_string()))?;
    supervise::run(setup, &Target::server(setup))
}

/// Runs the server start mode: starts the loop, when none runs, and the
/// detached server supervisor.
///
/// # Errors
///
/// Returns `Failed` for a live server, a port that cannot be bound, a live
/// record, or a program that cannot be started.
///
/// Implements: rust-watch/server-start
pub(crate) fn start(setup: &Setup) -> Result<Output, FeatureError> {
    if let Some(live) = read_server_record(&setup.root, &setup.home) {
        return Err(setup.failed(format!(
            "osq server is already running (pid {}). Log: {}. Stop it with osq server stop",
            live.pid, live.log
        )));
    }
    let port = setup.config.serve.server.port;
    check_port(setup, port)?;
    let mut text = String::new();
    let state = read_watch_state(&setup.root, &setup.home);
    if state.service.is_none() && state.watcher.is_none() {
        text.push_str(&start::run(setup)?.text);
    }
    let log = server_log(setup);
    let pid = start::spawn_supervisor(
        setup,
        &["server", "--supervisor"],
        &log,
        "cannot start the server",
    )?;
    let _ = writeln!(
        text,
        "osq server is running in the background (pid {pid}) at {}. Log: {}",
        url(setup),
        log.display()
    );
    Ok(Output::text(text))
}

/// Runs the server stop mode: removes the server's record, waits for its
/// supervisor, then stops the watch service.
///
/// # Errors
///
/// Returns `Failed` when a record cannot be removed or the watch stop fails.
///
/// Implements: rust-watch/server-stop
pub(crate) fn stop(setup: &Setup) -> Result<Output, FeatureError> {
    let mut text = match read_server_record(&setup.root, &setup.home) {
        Some(server) => stop_server(setup, &server)?,
        None => "osq server is not running\n".to_owned(),
    };
    text.push_str(&stop::run(setup)?.text);
    Ok(Output::text(text))
}

/// Removes one live server's record and waits for its supervisor to end.
///
/// Never signals the supervisor, so a running command is never cut off.
fn stop_server(setup: &Setup, server: &ServerRecord) -> Result<String, FeatureError> {
    let Ok(pid) = u32::try_from(server.pid) else {
        return Ok("osq server is not running\n".to_owned());
    };
    remove_watch_record(&setup.dir, "server", pid)
        .map_err(|error| setup.failed(error.to_string()))?;
    let record = ProcessRecord {
        pid,
        pgid: pid,
        start_ticks: None,
    };
    if stop::ended_within(&record, setup.config.watch.stop_wait) {
        Ok(format!("osq server stopped (pid {pid})\n"))
    } else {
        Ok(format!(
            "osq server is stopping after its running action (pid {pid})\n"
        ))
    }
}

/// Refuses a port that cannot be bound on loopback.
fn check_port(setup: &Setup, port: u16) -> Result<(), FeatureError> {
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|error| {
            setup.failed(format!(
                "cannot listen on 127.0.0.1:{port}: {error}; the server of another project may use it, so set another port under [serve.server] in osq.toml"
            ))
        })?;
    drop(listener);
    Ok(())
}

/// The server's log path, `server.log` in the watch state folder.
fn server_log(setup: &Setup) -> std::path::PathBuf {
    setup.dir.join("server.log")
}

/// The address the server answers at, for its configured port and project.
fn url(setup: &Setup) -> String {
    let port = setup.config.serve.server.port;
    let project = setup.config.serve.server.project_name(&setup.root);
    format!("http://127.0.0.1:{port}/p/{project}/")
}
