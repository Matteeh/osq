//! The serve feature: reads `--port`, reads the config, binds loopback and
//! answers HTTP until a signal (ADR 034 section 1).

use std::cell::Cell;
use std::io::Write;
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use osq_core::{Access, Command, CommandGroup, Feature, FeatureError, Invocation, Output};
use osq_kernel_config::{Config, load_config};
use osq_kernel_loop::{NewsStop, Registry};
use osq_kernel_storage::read_server_record;

use crate::dashboard::Dashboard;
use crate::dispatch::{Dispatch, Project};
use crate::http::{HttpServer, HttpSettings};
use crate::watch;

/// The usage text when the arguments are not none or `--port <port>`.
const EXPECTED_USAGE: &str = "expected [--port <port>]";

/// The usage text when a port is not in 0 through 65535.
const MUST_BE_PORT: &str = "the port must be an integer from 0 through 65535";

/// The exit code that asks the supervisor for a new build.
const NEW_BUILD_CODE: i32 = 75;

/// How `serve` runs: locally on a port, or as an osq server.
enum Mode {
    /// Answer on loopback for this machine.
    Local(Option<u16>),
    /// Answer as an osq server for other machines.
    Server,
}

/// The serve feature: starts the project's HTTP server on loopback.
///
/// Implements: rust-server/serve-command
pub struct ServeFeature {
    /// The function that builds a fresh feature list for each lookup and call.
    registry: Registry,
}

impl ServeFeature {
    /// Builds the serve feature from the CLI's feature registry.
    ///
    /// Implements: rust-server/serve-command
    #[must_use]
    pub fn new(registry: Registry) -> Self {
        Self { registry }
    }

    /// Runs `serve` after reading its optional port and the project's config.
    fn serve(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let mode = read_args(&invocation.args)?;
        let config = load_config(&invocation.root).map_err(|error| failed(error.to_string()))?;
        if !invocation.root.join("openspec").is_dir() {
            return Err(failed(format!(
                "no openspec folder in {}; run osq init first",
                invocation.root.display()
            )));
        }
        match mode {
            Mode::Local(port) => self.serve_local(invocation, &config, port),
            Mode::Server => self.serve_server(invocation, &config),
        }
    }

    /// Serves this machine until a signal.
    fn serve_local(
        &self,
        invocation: &Invocation,
        config: &Config,
        port: Option<u16>,
    ) -> Result<Output, FeatureError> {
        let port = port.unwrap_or(config.serve.port);
        let listener = bind(port)?;
        let dispatch = Dispatch::new(self.registry, Project::at(invocation.root.clone()));
        let server = start_http(listener, dispatch, config)?;
        let stop = start_watch(invocation, config, &server)?;
        let address = server.address();
        server.run_until_signal(|| print_address(address));
        stop.stop();
        Ok(Output::text(""))
    }

    /// Serves as an osq server until its record is gone or a new build lands.
    fn serve_server(
        &self,
        invocation: &Invocation,
        config: &Config,
    ) -> Result<Output, FeatureError> {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| failed("HOME is not set"))?;
        let program = ProgramFile::capture();
        let listener = bind(config.serve.server.port)?;
        let name = config
            .serve
            .server
            .name
            .clone()
            .unwrap_or_else(machine_name);
        let project = Project {
            name: config.serve.server.project_name(&invocation.root),
            root: invocation.root.clone(),
        };
        let dispatch = Dispatch::new(self.registry, project)
            .as_server()
            .named(name, &home);
        let server = start_http(listener, dispatch, config)?;
        let stop = start_watch(invocation, config, &server)?;
        let address = server.address();
        let code = Cell::new(0);
        server.run_until(
            || print_address(address),
            || match end_server(&invocation.root, &home, &program) {
                Some(end) => {
                    code.set(end);
                    true
                }
                None => false,
            },
        );
        stop.stop();
        Ok(Output::with_code("", code.get()))
    }
}

impl Feature for ServeFeature {
    /// The feature's name, `serve`.
    ///
    /// Implements: rust-server/serve-command
    fn name(&self) -> &'static str {
        "serve"
    }

    /// The feature's one command, `serve`.
    ///
    /// Implements: rust-server/serve-command
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "serve",
                "answer the project's documents over HTTP on this machine",
                "[--port <port>]",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_option("--port <port>", "listen on this port instead of serve.port")
            .with_access(Access::Local),
        ]
    }

    /// Runs `serve`, or refuses another command.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command, `Usage` for malformed
    /// arguments and `Failed` for the config, project, listener or server.
    ///
    /// Implements: rust-server/serve-command
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        match invocation.command.as_str() {
            "serve" => self.serve(invocation),
            other => Err(FeatureError::unknown_command(other)),
        }
    }
}

/// Reads none, `--port` and a port, or `--server` alone.
fn read_args(args: &[String]) -> Result<Mode, FeatureError> {
    match args {
        [] => Ok(Mode::Local(None)),
        [flag] if flag == "--server" => Ok(Mode::Server),
        [flag, value] if flag == "--port" => value
            .parse::<u16>()
            .map(|port| Mode::Local(Some(port)))
            .map_err(|_| FeatureError::usage("serve", MUST_BE_PORT)),
        _ => Err(FeatureError::usage("serve", EXPECTED_USAGE)),
    }
}

/// Binds loopback on `port`, or gives the serve failure.
fn bind(port: u16) -> Result<TcpListener, FeatureError> {
    TcpListener::bind(("127.0.0.1", port))
        .map_err(|error| failed(format!("cannot listen on 127.0.0.1:{port}: {error}")))
}

/// Starts the HTTP server over the listener and the config's settings.
fn start_http(
    listener: TcpListener,
    dispatch: Dispatch,
    config: &Config,
) -> Result<HttpServer, FeatureError> {
    let settings = HttpSettings {
        allowed_hosts: config.serve.allowed_hosts.clone(),
        max_calls: config.serve.max_calls,
        dashboard: Dashboard::built(),
    };
    HttpServer::start(listener, dispatch, settings).map_err(|error| failed(error.to_string()))
}

/// Starts the project watch and gives its stop handle.
fn start_watch(
    invocation: &Invocation,
    config: &Config,
    server: &HttpServer,
) -> Result<NewsStop, FeatureError> {
    watch::start(&invocation.root, config, server.announcer()).map_err(|error| {
        failed(format!(
            "cannot watch {}: {}",
            error.path.display(),
            error.message
        ))
    })
}

/// Prints the loopback address the server answers on.
fn print_address(address: SocketAddr) {
    let mut stdout = std::io::stdout();
    let _ = writeln!(stdout, "http://127.0.0.1:{}/", address.port());
    let _ = stdout.flush();
}

/// The machine's name as `/proc/sys/kernel/hostname` has it.
fn machine_name() -> String {
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|name| name.trim().to_owned())
        .unwrap_or_default()
}

/// Why a server ends, or none while it should keep going.
fn end_server(root: &Path, home: &Path, program: &ProgramFile) -> Option<i32> {
    if read_server_record(root, home).is_none() {
        return Some(0);
    }
    if program.changed() {
        return Some(NEW_BUILD_CODE);
    }
    None
}

/// The program file's size and modified time at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stamp {
    /// The file's size in bytes.
    size: u64,
    /// The file's modified time, when the filesystem gives one.
    modified: Option<SystemTime>,
}

/// The running program's file and the stamp it had when the server started.
struct ProgramFile {
    /// The program's path, when the system names one.
    path: Option<PathBuf>,
    /// The stamp the program had at the start.
    stamp: Option<Stamp>,
}

impl ProgramFile {
    /// Reads the current program's path and stamp.
    fn capture() -> Self {
        let path = std::env::current_exe().ok();
        let stamp = path.as_deref().and_then(read_stamp);
        Self { path, stamp }
    }

    /// Whether the program's file has another size or modified time.
    ///
    /// A file that is missing for a moment is no new build.
    fn changed(&self) -> bool {
        let (Some(path), Some(before)) = (&self.path, self.stamp) else {
            return false;
        };
        let Some(after) = read_stamp(path) else {
            return false;
        };
        after.size != before.size || after.modified != before.modified
    }
}

/// Reads a file's size and modified time, or none when it is missing.
fn read_stamp(path: &Path) -> Option<Stamp> {
    let metadata = std::fs::metadata(path).ok()?;
    Some(Stamp {
        size: metadata.len(),
        modified: metadata.modified().ok(),
    })
}

/// Builds the one failure a serve step gives.
fn failed(message: impl Into<String>) -> FeatureError {
    FeatureError::failed("serve", message)
}
