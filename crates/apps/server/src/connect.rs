//! The mcp feature: reads `--cwd`, refuses a configured server, checks for
//! `openspec` and serves the MCP tools over stdio (ADR 034 section 6).

use std::fs;
use std::path::Path;

use osq_core::{Access, Command, CommandGroup, Feature, FeatureError, Invocation, Output};
use osq_kernel_loop::Registry;

use crate::dispatch::{Dispatch, Project};
use crate::mcp::McpServer;

/// The usage text when the arguments are not none or `--cwd <dir>`.
const EXPECTED_USAGE: &str = "expected [--cwd <dir>]";

/// The failure text when `OSQ_SERVER` is configured.
const CONFIGURED_SERVER: &str =
    "OSQ_SERVER is set, and osq mcp cannot reach a server yet; unset it, or run osq-ts mcp";

/// The mcp feature: serves the project's planning tools over stdio.
///
/// Implements: rust-server/mcp-command
pub struct McpFeature {
    /// The function that builds a fresh feature list for each lookup and call.
    registry: Registry,
}

impl McpFeature {
    /// Builds the mcp feature from the CLI's feature registry.
    ///
    /// Implements: rust-server/mcp-command
    #[must_use]
    pub fn new(registry: Registry) -> Self {
        Self { registry }
    }

    /// Serves the MCP tools for the selected project until stdin ends.
    ///
    /// # Errors
    ///
    /// Returns `Usage` for malformed arguments and `Failed` for a missing
    /// folder, a configured server, a missing `openspec` folder or an IO error.
    ///
    /// Implements: rust-server/mcp-command
    fn mcp(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let folder = read_folder(&invocation.args, &invocation.root)?;
        if std::env::var_os("OSQ_SERVER").is_some_and(|value| !value.is_empty()) {
            return Err(failed(CONFIGURED_SERVER));
        }
        if !folder.join("openspec").is_dir() {
            return Err(failed(format!(
                "no openspec folder in {}; run osq init first",
                folder.display()
            )));
        }
        let project = Project::at(folder);
        let dispatch = Dispatch::new(self.registry, project.clone());
        McpServer::new(dispatch, project)
            .serve_stdio()
            .map_err(|error| failed(error.to_string()))?;
        Ok(Output::text(""))
    }
}

impl Feature for McpFeature {
    /// The feature's name, `mcp`.
    ///
    /// Implements: rust-server/mcp-command
    fn name(&self) -> &'static str {
        "mcp"
    }

    /// The feature's one command, `mcp`.
    ///
    /// Implements: rust-server/mcp-command
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new(
                "mcp",
                "serve the planning tools to an MCP client over stdio",
                "[--cwd <dir>]",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_option(
                "--cwd <dir>",
                "the project folder; defaults to the process folder",
            )
            .with_access(Access::Local),
        ]
    }

    /// Runs `mcp`, or refuses another command.
    ///
    /// # Errors
    ///
    /// Returns `UnknownCommand` for another command, `Usage` for malformed
    /// arguments and `Failed` for the folder, environment, project or server.
    ///
    /// Implements: rust-server/mcp-command
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        match invocation.command.as_str() {
            "mcp" => self.mcp(invocation),
            other => Err(FeatureError::unknown_command(other)),
        }
    }
}

/// Reads none or `--cwd` and an existing folder, relative to the root.
fn read_folder(args: &[String], root: &Path) -> Result<std::path::PathBuf, FeatureError> {
    let folder = match args {
        [] => root.to_path_buf(),
        [flag, value] if flag == "--cwd" => root.join(value),
        _ => return Err(FeatureError::usage("mcp", EXPECTED_USAGE)),
    };
    fs::read_dir(&folder)
        .map_err(|error| failed(format!("cannot open {}: {error}", folder.display())))?;
    Ok(folder)
}

/// Builds the one failure an mcp step gives.
fn failed(message: impl Into<String>) -> FeatureError {
    FeatureError::failed("mcp", message)
}
