//! The watch feature's `Feature` implementation and the setup every mode runs
//! with.

use std::path::PathBuf;

use osq_core::{Access, Command, CommandGroup, Feature, FeatureError, Invocation, Output};
use osq_kernel_config::{Config, load_config};
use osq_kernel_loop::{Clock, Registry, SystemClock};
use osq_kernel_storage::{WatcherMode, read_watch_state, watch_state_dir};

use crate::service::write_service_record;
use crate::{run_loop, server, start, stop, supervise};

/// Everything one watch or server mode runs with.
pub(crate) struct Setup {
    /// The project root the loop and its lanes work in.
    pub(crate) root: PathBuf,
    /// The home folder the watch state folder sits under.
    pub(crate) home: PathBuf,
    /// The project's watch state folder.
    pub(crate) dir: PathBuf,
    /// The watch service's log, `watch.log` in the state folder.
    pub(crate) log: PathBuf,
    /// The installed `osq` program the service starts and reads.
    pub(crate) program: PathBuf,
    /// The function the loop and a supervisor's loop build features with.
    pub(crate) registry: Registry,
    /// The project's settings, read once.
    pub(crate) config: Config,
    /// The command whose failures this setup names.
    pub(crate) command: &'static str,
}

impl Setup {
    /// Builds the one failure a mode of this setup gives.
    pub(crate) fn failed(&self, message: impl Into<String>) -> FeatureError {
        FeatureError::failed(self.command, message)
    }
}

/// The one mode a watch argument list names.
enum Mode {
    /// The loop, in a terminal.
    Terminal,
    /// The loop, under the supervisor.
    Worker,
    /// The supervisor.
    Supervisor,
    /// Start the service.
    Background,
    /// Stop the service.
    Stop,
}

/// The one mode a server argument list names.
enum ServerMode {
    /// Start the server, and the loop when none runs.
    Start,
    /// Stop the server and the background loop.
    Stop,
    /// Keep the server running under a supervisor.
    Supervisor,
}

/// The watch feature: the loop, its service and the project's records.
///
/// Implements: rust-watch/watch-command
pub struct WatchFeature {
    /// The function the loop builds its features with.
    registry: Registry,
    /// The `osq` program, or why this process cannot name itself.
    program: Result<PathBuf, String>,
    /// The home folder, or none to read `HOME`.
    home: Option<PathBuf>,
}

impl WatchFeature {
    /// Builds the watch feature from the loop's feature registry.
    ///
    /// The program defaults to this process and the home folder to `HOME`.
    ///
    /// Implements: rust-watch/watch-command
    #[must_use]
    pub fn new(registry: Registry) -> Self {
        Self {
            registry,
            program: std::env::current_exe().map_err(|error| error.to_string()),
            home: None,
        }
    }

    /// Sets the `osq` program the service starts and reads for a new build.
    ///
    /// Implements: rust-watch/watch-command
    #[must_use]
    pub fn with_program(mut self, program: impl Into<PathBuf>) -> Self {
        self.program = Ok(program.into());
        self
    }

    /// Sets the home folder the project's records live under.
    ///
    /// Implements: rust-watch/watch-command
    #[must_use]
    pub fn with_home(mut self, home: impl Into<PathBuf>) -> Self {
        self.home = Some(home.into());
        self
    }

    /// Runs `watch` with one mode from its arguments.
    ///
    /// # Errors
    ///
    /// Returns `Usage` before any read or write for another argument list,
    /// `UnknownCommand` for another command, and `Failed` for a missing home,
    /// a refused config, a folder that is no project, a missing program, a
    /// live record or a mode that fails.
    ///
    /// Implements: rust-watch/watch-command
    fn watch(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let mode = read_mode(&invocation.args)?;
        let needs_program = !matches!(mode, Mode::Stop);
        let setup = self.prepare(invocation, "watch", needs_program)?;
        match mode {
            Mode::Terminal => run_loop::run(&setup, WatcherMode::Terminal),
            Mode::Worker => run_loop::run(&setup, WatcherMode::Background),
            Mode::Supervisor => supervise_watch(&setup),
            Mode::Background => start::run(&setup),
            Mode::Stop => stop::run(&setup),
        }
    }

    /// Runs `server` with one mode from its arguments.
    ///
    /// # Errors
    ///
    /// Returns `Usage` before any read or write for another argument list,
    /// `UnknownCommand` for another command, and `Failed` for a missing home,
    /// a refused config, a folder that is no project, a missing program, a
    /// live record or a mode that fails.
    ///
    /// Implements: rust-watch/server-command
    fn server(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let mode = read_server_mode(&invocation.args)?;
        let needs_program = !matches!(mode, ServerMode::Stop);
        let setup = self.prepare(invocation, "server", needs_program)?;
        match mode {
            ServerMode::Start => server::start(&setup),
            ServerMode::Stop => server::stop(&setup),
            ServerMode::Supervisor => server::supervisor(&setup),
        }
    }

    /// Reads the home, config, state folder, project and program a mode needs.
    fn prepare(
        &self,
        invocation: &Invocation,
        command: &'static str,
        needs_program: bool,
    ) -> Result<Setup, FeatureError> {
        let home = self.home(command)?;
        let config = load_config(&invocation.root)
            .map_err(|error| FeatureError::failed(command, error.to_string()))?;
        let dir = watch_state_dir(&invocation.root, &home);
        let log = dir.join("watch.log");
        let program = if needs_program {
            if !invocation.root.join("openspec").is_dir() {
                return Err(FeatureError::failed(
                    command,
                    format!(
                        "no openspec folder in {}; run osq init first",
                        invocation.root.display()
                    ),
                ));
            }
            self.program(command)?
        } else {
            PathBuf::new()
        };
        Ok(Setup {
            root: invocation.root.clone(),
            home,
            dir,
            log,
            program,
            registry: self.registry,
            config,
            command,
        })
    }

    /// The home folder, or `HOME`, or `HOME is not set`.
    fn home(&self, command: &'static str) -> Result<PathBuf, FeatureError> {
        match &self.home {
            Some(home) => Ok(home.clone()),
            None => std::env::var_os("HOME")
                .map(PathBuf::from)
                .ok_or_else(|| FeatureError::failed(command, "HOME is not set")),
        }
    }

    /// The program this process was started from, or why it cannot be read.
    fn program(&self, command: &'static str) -> Result<PathBuf, FeatureError> {
        self.program.clone().map_err(|message| {
            FeatureError::failed(command, format!("cannot find the osq program: {message}"))
        })
    }
}

impl Feature for WatchFeature {
    /// The feature's name, `watch`.
    ///
    /// Implements: rust-watch/watch-command
    fn name(&self) -> &'static str {
        "watch"
    }

    /// The feature's two commands, `watch` and `server`.
    ///
    /// Implements: rust-watch/watch-command
    /// Implements: rust-watch/server-command
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "watch",
                "run the loop that runs approved changes",
                "[--background | --stop]",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_option("--background", "run the loop as a background service")
            .with_option("--stop", "stop the background service"),
            Command::new(
                "server",
                "run the dashboard for other machines, and the loop, in the background",
                "start | stop",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_argument("start", "start the server, and the loop when none runs")
            .with_argument("stop", "stop the server and the background loop")
            .with_access(Access::Local),
        ]
    }

    /// Runs `watch` or `server` in the mode its arguments name.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command and whatever the feature
    /// method returns for the arguments and the mode.
    ///
    /// Implements: rust-watch/watch-command
    /// Implements: rust-watch/server-command
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        match invocation.command.as_str() {
            "watch" => self.watch(invocation),
            "server" => self.server(invocation),
            other => Err(FeatureError::unknown_command(other)),
        }
    }
}

/// Writes the service record and runs the watch supervisor.
fn supervise_watch(setup: &Setup) -> Result<Output, FeatureError> {
    let pid = std::process::id();
    write_service_record(&setup.dir, pid, SystemClock.now_ms(), &setup.log)
        .map_err(|error| setup.failed(error.to_string()))?;
    supervise::run(setup, &supervise::Target::watch(setup))
}

/// Reads the one mode the watch argument slice names.
fn read_mode(args: &[String]) -> Result<Mode, FeatureError> {
    match args {
        [] => Ok(Mode::Terminal),
        [argument] if argument == "--worker" => Ok(Mode::Worker),
        [argument] if argument == "--supervisor" => Ok(Mode::Supervisor),
        [argument] if argument == "--background" => Ok(Mode::Background),
        [argument] if argument == "--stop" => Ok(Mode::Stop),
        _ => Err(FeatureError::usage(
            "watch",
            "expected [--background | --stop]",
        )),
    }
}

/// Reads the one mode the server argument slice names.
fn read_server_mode(args: &[String]) -> Result<ServerMode, FeatureError> {
    match args {
        [argument] if argument == "start" => Ok(ServerMode::Start),
        [argument] if argument == "stop" => Ok(ServerMode::Stop),
        [argument] if argument == "--supervisor" => Ok(ServerMode::Supervisor),
        _ => Err(FeatureError::usage("server", "expected start or stop")),
    }
}

/// Refuses while a live service or watcher record holds the project.
///
/// A service record wins when both are live, and every reader counts a
/// record only while its pid is alive.
pub(crate) fn refuse_live_record(setup: &Setup) -> Result<(), FeatureError> {
    let state = read_watch_state(&setup.root, &setup.home);
    if let Some(service) = state.service {
        return Err(setup.failed(format!(
            "osq watch is already running in the background (pid {}). Log: {}. Stop it with osq watch --stop",
            service.pid, service.log
        )));
    }
    if let Some(watcher) = state.watcher {
        return Err(setup.failed(format!(
            "osq watch is already running in a terminal (pid {})",
            watcher.pid
        )));
    }
    Ok(())
}
