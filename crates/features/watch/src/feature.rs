//! The watch feature's `Feature` implementation and the setup every mode runs
//! with.

use std::path::PathBuf;

use osq_core::{Command, CommandGroup, Feature, FeatureError, Invocation, Output};
use osq_kernel_config::{Config, load_config};
use osq_kernel_loop::Registry;
use osq_kernel_storage::{WatcherMode, read_watch_state, watch_state_dir};

use crate::{run_loop, start, stop, supervise};

/// Everything one watch mode runs with.
pub(crate) struct Setup {
    /// The project root the loop and its lanes work in.
    pub(crate) root: PathBuf,
    /// The home folder the watch state folder sits under.
    pub(crate) home: PathBuf,
    /// The project's watch state folder.
    pub(crate) dir: PathBuf,
    /// The service's log, `watch.log` in the state folder.
    pub(crate) log: PathBuf,
    /// The installed `osq` program the service starts and reads.
    pub(crate) program: PathBuf,
    /// The function the loop and a supervisor's loop build features with.
    pub(crate) registry: Registry,
    /// The project's settings, read once.
    pub(crate) config: Config,
}

/// The one mode an argument list names.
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
        let home = self.home()?;
        let config = load_config(&invocation.root).map_err(|error| failed(error.to_string()))?;
        let dir = watch_state_dir(&invocation.root, &home);
        let log = dir.join("watch.log");
        let program = match mode {
            Mode::Stop => PathBuf::new(),
            Mode::Terminal | Mode::Worker | Mode::Supervisor | Mode::Background => {
                if !invocation.root.join("openspec").is_dir() {
                    return Err(failed(format!(
                        "no openspec folder in {}; run osq init first",
                        invocation.root.display()
                    )));
                }
                self.program()?
            }
        };
        let setup = Setup {
            root: invocation.root.clone(),
            home,
            dir,
            log,
            program,
            registry: self.registry,
            config,
        };
        match mode {
            Mode::Terminal => run_loop::run(&setup, WatcherMode::Terminal),
            Mode::Worker => run_loop::run(&setup, WatcherMode::Background),
            Mode::Supervisor => supervise::run(&setup),
            Mode::Background => start::run(&setup),
            Mode::Stop => stop::run(&setup),
        }
    }

    /// The home folder, or `HOME`, or `HOME is not set`.
    fn home(&self) -> Result<PathBuf, FeatureError> {
        match &self.home {
            Some(home) => Ok(home.clone()),
            None => std::env::var_os("HOME")
                .map(PathBuf::from)
                .ok_or_else(|| failed("HOME is not set")),
        }
    }

    /// The program this process was started from, or why it cannot be read.
    fn program(&self) -> Result<PathBuf, FeatureError> {
        self.program
            .clone()
            .map_err(|message| failed(format!("cannot find the osq program: {message}")))
    }
}

impl Feature for WatchFeature {
    /// The feature's name, `watch`.
    ///
    /// Implements: rust-watch/watch-command
    fn name(&self) -> &'static str {
        "watch"
    }

    /// The feature's one command, `watch`.
    ///
    /// Implements: rust-watch/watch-command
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
        ]
    }

    /// Runs `watch` in the mode its arguments name.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command and whatever the watch
    /// method returns for the arguments and the mode.
    ///
    /// Implements: rust-watch/watch-command
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        match invocation.command.as_str() {
            "watch" => self.watch(invocation),
            other => Err(FeatureError::unknown_command(other)),
        }
    }
}

/// Reads the one mode the argument slice names.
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

/// Refuses while a live service or watcher record holds the project.
///
/// A service record wins when both are live, and every reader counts a
/// record only while its pid is alive.
pub(crate) fn refuse_live_record(setup: &Setup) -> Result<(), FeatureError> {
    let state = read_watch_state(&setup.root, &setup.home);
    if let Some(service) = state.service {
        return Err(failed(format!(
            "osq watch is already running in the background (pid {}). Log: {}. Stop it with osq watch --stop",
            service.pid, service.log
        )));
    }
    if let Some(watcher) = state.watcher {
        return Err(failed(format!(
            "osq watch is already running in a terminal (pid {})",
            watcher.pid
        )));
    }
    Ok(())
}

/// Builds the one failure a watch mode gives.
pub(crate) fn failed(message: impl Into<String>) -> FeatureError {
    FeatureError::failed("watch", message)
}
