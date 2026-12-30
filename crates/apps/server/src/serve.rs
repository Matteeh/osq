//! The serve feature: reads `--port`, reads the config, binds loopback and
//! answers HTTP until a signal (ADR 034 section 1).

use std::io::Write;
use std::net::TcpListener;

use osq_core::{Access, Command, CommandGroup, Feature, FeatureError, Invocation, Output};
use osq_kernel_config::load_config;
use osq_kernel_loop::Registry;

use crate::dashboard::Dashboard;
use crate::dispatch::{Dispatch, Project};
use crate::http::{HttpServer, HttpSettings};
use crate::watch;

/// The usage text when the arguments are not none or `--port <port>`.
const EXPECTED_USAGE: &str = "expected [--port <port>]";

/// The usage text when a port is not in 0 through 65535.
const MUST_BE_PORT: &str = "the port must be an integer from 0 through 65535";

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
        let port = read_port(&invocation.args)?;
        let config = load_config(&invocation.root).map_err(|error| failed(error.to_string()))?;
        if !invocation.root.join("openspec").is_dir() {
            return Err(failed(format!(
                "no openspec folder in {}; run osq init first",
                invocation.root.display()
            )));
        }
        let port = port.unwrap_or(config.serve.port);
        let listener = TcpListener::bind(("127.0.0.1", port))
            .map_err(|error| failed(format!("cannot listen on 127.0.0.1:{port}: {error}")))?;
        let dispatch = Dispatch::new(self.registry, Project::at(invocation.root.clone()));
        let settings = HttpSettings {
            allowed_hosts: config.serve.allowed_hosts.clone(),
            max_calls: config.serve.max_calls,
            dashboard: Dashboard::built(),
        };
        let server = HttpServer::start(listener, dispatch, settings)
            .map_err(|error| failed(error.to_string()))?;
        let stop =
            watch::start(&invocation.root, &config, server.announcer()).map_err(|error| {
                failed(format!(
                    "cannot watch {}: {}",
                    error.path.display(),
                    error.message
                ))
            })?;
        let address = server.address();
        server.run_until_signal(|| {
            let mut stdout = std::io::stdout();
            let _ = writeln!(stdout, "http://127.0.0.1:{}/", address.port());
            let _ = stdout.flush();
        });
        stop.stop();
        Ok(Output::text(""))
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

/// Reads none or `--port` and a port in 0 through 65535.
fn read_port(args: &[String]) -> Result<Option<u16>, FeatureError> {
    match args {
        [] => Ok(None),
        [flag, value] if flag == "--port" => value
            .parse::<u16>()
            .map(Some)
            .map_err(|_| FeatureError::usage("serve", MUST_BE_PORT)),
        _ => Err(FeatureError::usage("serve", EXPECTED_USAGE)),
    }
}

/// Builds the one failure a serve step gives.
fn failed(message: impl Into<String>) -> FeatureError {
    FeatureError::failed("serve", message)
}
