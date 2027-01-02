//! Starting Claude Code through the process runner and translating its stream.

use std::time::Duration;

use osq_core::event::Event;
use osq_kernel_config::{Config, Timeouts};
use osq_kernel_runners::{Harness, HarnessExit, StartError, StartRequest};

use super::{
    ClaudeStreamState, claude_args, claude_line_events, resolve_claude_binary, trimmed_non_blank,
};
use crate::launch;
use crate::process::{ProcessOutcome, ProcessSpec};

/// The variable that holds an API key, which `--bare` needs.
const API_KEY: &str = "ANTHROPIC_API_KEY";

/// The names Claude Code reads for its login and credentials, in TypeScript's order.
const AGENT_ENV: &[&str] = &[
    API_KEY,
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "CLAUDE_CODE_OAUTH_TOKEN",
    "CLAUDE_CONFIG_DIR",
];

/// The Claude Code adapter for the runners kernel's harness port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeHarness {
    /// The claude program to start.
    bin: String,
    /// Whether the Bash tool runs in Claude Code's sandbox.
    sandbox: bool,
    /// How long the runner waits after a stopped program.
    kill_grace: Duration,
    /// How often a detached start reads the output files.
    output_poll: Duration,
}

impl ClaudeHarness {
    /// Creates a harness that starts `bin` with `kill_grace`.
    ///
    /// Implements: rust-harnesses/claude-harness
    #[must_use]
    pub fn new(bin: String, sandbox: bool, kill_grace: Duration) -> Self {
        Self {
            bin,
            sandbox,
            kill_grace,
            output_poll: Timeouts::default().output_poll,
        }
    }

    /// Builds a harness from the loaded config.
    ///
    /// Implements: rust-harnesses/claude-harness
    #[must_use]
    pub fn from_config(config: &Config) -> Self {
        Self {
            bin: resolve_claude_binary(config.claude.bin.as_deref()),
            sandbox: config.claude.sandbox,
            kill_grace: config.timeouts.harness_kill_grace,
            output_poll: config.timeouts.output_poll,
        }
    }

    /// Builds the process request for one Claude Code start.
    ///
    /// Implements: rust-harnesses/claude-harness
    fn process_spec(&self, request: &StartRequest) -> ProcessSpec {
        let bare = trimmed_non_blank(request.env.get(API_KEY).map(String::as_str)).is_some();
        ProcessSpec {
            program: self.bin.clone(),
            args: claude_args(
                self.sandbox,
                bare,
                request.model.as_deref(),
                &request.prompt,
            ),
            cwd: request.cwd.clone(),
            env: request.env.clone(),
            timeout: request.timeout,
            kill_grace: self.kill_grace,
        }
    }
}

/// Describes why a start failed, in the order the spec names.
///
/// Implements: rust-harnesses/claude-harness
fn failure(
    outcome: &ProcessOutcome,
    state: &ClaudeStreamState,
    stall: Option<Duration>,
) -> Option<String> {
    if outcome.stalled {
        return Some(launch::stall_error(stall.unwrap_or_default()));
    }
    if outcome.exit_code == 0 {
        return None;
    }
    if outcome.timed_out {
        return Some(launch::TIMEOUT_ERROR.to_owned());
    }
    state
        .error()
        .or_else(|| trimmed_non_blank(Some(&outcome.stderr)))
        .map(str::to_owned)
}

impl Harness for ClaudeHarness {
    /// Returns the names Claude Code reads for its login and credentials.
    ///
    /// Implements: rust-harnesses/claude-harness
    fn agent_env(&self) -> Vec<String> {
        AGENT_ENV.iter().map(|name| (*name).to_owned()).collect()
    }

    /// Returns no version, since no preflight runs.
    ///
    /// Implements: rust-harnesses/claude-harness
    fn harness_version(&self) -> Option<String> {
        None
    }

    /// Starts one Claude Code run and gives each translated line to `on_event`.
    ///
    /// Implements: rust-harnesses/claude-harness
    fn start(
        &mut self,
        request: &StartRequest,
        on_event: &mut dyn FnMut(Event),
    ) -> Result<HarnessExit, StartError> {
        launch::check_adoption(request)?;
        let mut state = ClaudeStreamState::default();
        let project_root = request.cwd.to_string_lossy().into_owned();
        let spec = self.process_spec(request);
        let outcome = launch::run_launch(
            &spec,
            request,
            request.record.as_deref(),
            self.output_poll,
            &mut |line| {
                for event in claude_line_events(line, &project_root, &mut state) {
                    on_event(event);
                }
            },
        )
        .map_err(|error| StartError {
            message: error.to_string(),
        })?;
        Ok(HarnessExit {
            exit_code: outcome.exit_code,
            timed_out: outcome.timed_out || outcome.stalled,
            stalled: outcome.stalled,
            error: failure(&outcome, &state, request.stall),
        })
    }
}
