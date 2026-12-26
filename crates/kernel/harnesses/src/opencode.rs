//! Opencode's headless arguments, binary choice and JSON stream translation.
//!
//! The adapter holds no state beyond one stream's accumulated token counts.
//! Each stdout line becomes the core events opencode 2's `run --format json`
//! implies, and a session export fills in the last step its stream misses.

mod harness;
mod session;
mod stream;

use std::collections::BTreeMap;

use osq_core::event::Event;
use osq_core::event::TokensData;

pub use harness::OpencodeHarness;

/// The environment variable that overrides the configured opencode program.
const OPENCODE_PATH: &str = "OPENCODE_PATH";

/// The opencode program used when neither a setting nor the environment names one.
const DEFAULT_PROGRAM: &str = "opencode";

/// The opencode settings a runner chose for one task.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpencodeSettings {
    /// The agent opencode runs.
    pub agent: String,
    /// The model variant appended to the model argument, when set.
    pub variant: Option<String>,
}

/// What an opencode stream remembers between lines.
#[derive(Debug, Clone, Default)]
pub struct OpencodeStreamState {
    /// The session id the last line named, when it named one.
    session_id: Option<String>,
    /// The error message the last error line carried, when it carried one.
    error: Option<String>,
    /// Prompt tokens streamed so far.
    prompt_tokens: u64,
    /// Candidate tokens streamed so far.
    candidate_tokens: u64,
    /// Cached tokens streamed so far.
    cached_tokens: u64,
    /// Reasoning tokens streamed so far.
    reasoning_tokens: u64,
    /// Cost streamed so far.
    cost: f64,
}

impl OpencodeStreamState {
    /// The session id the stream has named, when it named one.
    ///
    /// Implements: rust-harnesses/opencode-stream-events
    #[must_use]
    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }

    /// The error message the stream last reported, when it reported one.
    ///
    /// Implements: rust-harnesses/opencode-stream-events
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
}

/// Builds opencode 2's arguments for one headless task run.
///
/// Implements: rust-harnesses/opencode-arguments
#[must_use]
pub fn opencode_args(
    settings: &OpencodeSettings,
    model: Option<&str>,
    prompt: &str,
) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "run".to_owned(),
        prompt.to_owned(),
        "--standalone".to_owned(),
        "--agent".to_owned(),
        settings.agent.clone(),
        "--auto".to_owned(),
        "--format".to_owned(),
        "json".to_owned(),
    ];
    if let Some(model) = trimmed_non_blank(model) {
        args.push("--model".to_owned());
        args.push(model_argument(model, settings.variant.as_deref()));
    }
    args
}

/// Returns the model argument, appending a variant unless the model has one.
fn model_argument(model: &str, variant: Option<&str>) -> String {
    if model.contains('#') {
        return model.to_owned();
    }
    match trimmed_non_blank(variant) {
        Some(variant) => format!("{model}#{variant}"),
        None => model.to_owned(),
    }
}

/// Returns a string trimmed when it is set and not blank.
fn trimmed_non_blank(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

/// Chooses opencode's program from the environment, the setting or the default.
///
/// Implements: rust-harnesses/opencode-binary
#[must_use]
pub fn resolve_opencode_binary(setting: Option<&str>, env: &BTreeMap<String, String>) -> String {
    if let Some(program) = trimmed_non_blank(env.get(OPENCODE_PATH).map(String::as_str)) {
        return program.to_owned();
    }
    if let Some(program) = trimmed_non_blank(setting) {
        return program.to_owned();
    }
    DEFAULT_PROGRAM.to_owned()
}

/// Turns one opencode stdout line into the core events it implies.
///
/// Implements: rust-harnesses/opencode-stream-events
#[must_use]
pub fn opencode_line_events(
    line: &str,
    project_root: &str,
    state: &mut OpencodeStreamState,
) -> Vec<Event> {
    stream::events(line, project_root, state)
}

/// Gives the tokens and cost a session export holds beyond the stream's events.
///
/// Implements: rust-harnesses/opencode-session-remainder
#[must_use]
pub fn opencode_session_remainder(export: &str, state: &OpencodeStreamState) -> Option<TokensData> {
    session::remainder(export, state)
}
