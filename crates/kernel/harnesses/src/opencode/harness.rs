//! Starting opencode through the process runner and translating its stream.

use std::collections::BTreeMap;
use std::time::Duration;

use osq_core::event::Event;
use osq_kernel_config::{Config, Timeouts};
use osq_kernel_runners::{Harness, HarnessExit, StartError, StartRequest};

use super::{
    OpencodeSettings, OpencodeStreamState, opencode_args, opencode_line_events,
    opencode_session_remainder, resolve_opencode_binary,
};
use crate::launch;
use crate::process::{ProcessOutcome, ProcessSpec, run_process};

/// The names opencode reads for its model and credentials, in TypeScript's order.
const AGENT_ENV: &[&str] = &[
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_DIR",
    "OPENCODE_API_KEY",
    "ANTHROPIC_API_KEY",
    "OPENAI_API_KEY",
    "DEEPSEEK_API_KEY",
    "OPENROUTER_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_GENERATIVE_AI_API_KEY",
    "GROQ_API_KEY",
    "XAI_API_KEY",
    "MISTRAL_API_KEY",
];

/// The opencode adapter for the runners kernel's harness port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpencodeHarness {
    /// The opencode program to start.
    bin: String,
    /// The agent and variant opencode runs with.
    settings: OpencodeSettings,
    /// How long the runner waits after a stopped program.
    kill_grace: Duration,
    /// How long the session export may take.
    export_timeout: Duration,
    /// How often a detached start reads the output files.
    output_poll: Duration,
}

impl OpencodeHarness {
    /// Creates a harness that starts `bin` with `settings` and `kill_grace`.
    ///
    /// Implements: rust-harnesses/opencode-harness
    #[must_use]
    pub fn new(
        bin: String,
        settings: OpencodeSettings,
        kill_grace: Duration,
        export_timeout: Duration,
    ) -> Self {
        Self {
            bin,
            settings,
            kill_grace,
            export_timeout,
            output_poll: Timeouts::default().output_poll,
        }
    }

    /// Builds a harness from the loaded config and the caller's variables.
    ///
    /// Implements: rust-harnesses/opencode-harness
    #[must_use]
    pub fn from_config(config: &Config, env: &BTreeMap<String, String>) -> Self {
        Self {
            bin: resolve_opencode_binary(config.opencode.bin.as_deref(), env),
            settings: OpencodeSettings {
                agent: config.opencode.agent.clone(),
                variant: config.opencode.variant.clone(),
            },
            kill_grace: config.timeouts.harness_kill_grace,
            export_timeout: config.timeouts.harness_preflight,
            output_poll: config.timeouts.output_poll,
        }
    }

    /// Builds the process request for one opencode start.
    ///
    /// Implements: rust-harnesses/opencode-harness
    fn process_spec(&self, request: &StartRequest) -> ProcessSpec {
        ProcessSpec {
            program: self.bin.clone(),
            args: opencode_args(&self.settings, request.model.as_deref(), &request.prompt),
            cwd: request.cwd.clone(),
            env: request.env.clone(),
            timeout: request.timeout,
            kill_grace: self.kill_grace,
        }
    }

    /// Reads the session export's tokens beyond the stream, as a final event.
    ///
    /// Implements: rust-harnesses/opencode-harness
    fn give_remainder(
        &self,
        request: &StartRequest,
        state: &OpencodeStreamState,
        on_event: &mut dyn FnMut(Event),
    ) {
        let Some(session) = state.session_id() else {
            return;
        };
        let spec = ProcessSpec {
            program: self.bin.clone(),
            args: vec![
                "session".to_owned(),
                "export".to_owned(),
                "--standalone".to_owned(),
                session.to_owned(),
            ],
            cwd: request.cwd.clone(),
            env: request.env.clone(),
            timeout: Some(self.export_timeout),
            kill_grace: self.kill_grace,
        };
        let mut lines = Vec::new();
        let mut collect = |line: &str| lines.push(line.to_owned());
        let export = run_process(&spec, &mut collect);
        drop(collect);
        if let Ok(export) = export
            && export.exit_code == 0
            && !export.timed_out
            && let Some(remainder) = opencode_session_remainder(&lines.join("\n"), state)
        {
            on_event(Event::Tokens(remainder));
        }
    }
}

/// Describes why a start failed, in the order the spec names.
///
/// Implements: rust-harnesses/opencode-harness
fn failure(
    outcome: &ProcessOutcome,
    state: &OpencodeStreamState,
    stall: Option<Duration>,
    stalled: bool,
) -> Option<String> {
    if stalled {
        return Some(launch::stall_error(stall.unwrap_or_default()));
    }
    if outcome.exit_code == 0 {
        return None;
    }
    if outcome.timed_out {
        return Some(launch::TIMEOUT_ERROR.to_owned());
    }
    if let Some(error) = state.error() {
        return Some(error.to_owned());
    }
    if outcome.stderr.trim().is_empty() {
        None
    } else {
        Some(outcome.stderr.clone())
    }
}

impl Harness for OpencodeHarness {
    /// Returns the names opencode reads for its model and credentials.
    ///
    /// Implements: rust-harnesses/opencode-harness
    fn agent_env(&self) -> Vec<String> {
        AGENT_ENV.iter().map(|name| (*name).to_owned()).collect()
    }

    /// Returns no version, since no preflight runs.
    ///
    /// Implements: rust-harnesses/opencode-harness
    fn harness_version(&self) -> Option<String> {
        None
    }

    /// Starts one opencode task and gives each translated line to `on_event`.
    ///
    /// Implements: rust-harnesses/opencode-harness
    fn start(
        &mut self,
        request: &StartRequest,
        on_event: &mut dyn FnMut(Event),
    ) -> Result<HarnessExit, StartError> {
        launch::check_adoption(request)?;
        let mut state = OpencodeStreamState::default();
        let project_root = request.cwd.to_string_lossy().into_owned();
        let spec = self.process_spec(request);
        let mut on_line = |line: &str| {
            for event in opencode_line_events(line, &project_root, &mut state) {
                on_event(event);
            }
        };
        let outcome = launch::run_launch(
            &spec,
            request,
            request.record.as_deref(),
            self.output_poll,
            &mut on_line,
        );
        drop(on_line);
        let outcome = outcome.map_err(|error| StartError {
            message: error.to_string(),
        })?;
        self.give_remainder(request, &state, on_event);
        let stalled = outcome.stalled;
        let error = failure(&outcome, &state, request.stall, stalled);
        Ok(HarnessExit {
            exit_code: outcome.exit_code,
            timed_out: outcome.timed_out || stalled,
            stalled,
            error,
        })
    }
}
