//! Claude Code's headless arguments, binary choice and JSON stream translation.
//!
//! One start is one `claude -p` process with no session, no settings file and
//! no MCP server of the person's. Each stdout line becomes the core events
//! Claude Code's `stream-json` output implies.

mod harness;
mod stream;

use std::collections::BTreeMap;

use osq_core::event::Event;

pub use harness::ClaudeHarness;

/// The claude program used when the setting names none.
const DEFAULT_PROGRAM: &str = "claude";

/// The arguments every start gets, in TypeScript's order.
const BASE_ARGS: &[&str] = &[
    "-p",
    "--output-format",
    "stream-json",
    "--verbose",
    "--no-session-persistence",
    "--permission-mode",
    "dontAsk",
    "--tools",
    "Bash,Read,Edit,Write,Glob,Grep",
    "--allowedTools",
    "Bash",
    "Read",
    "Edit(./**)",
    "Write(./**)",
    "Glob",
    "Grep",
    "--disallowedTools",
    "Bash(git:*)",
    "Bash(curl:*)",
    "Bash(wget:*)",
    "Bash(ssh:*)",
    "Bash(scp:*)",
    "Bash(sudo:*)",
    "--strict-mcp-config",
    "--disable-slash-commands",
    "--setting-sources",
    "",
    "--settings",
];

/// The settings every start gets: no auto-memory.
const SETTINGS: &str = r#"{"autoMemoryEnabled":false}"#;

/// The settings of a sandboxed start: no auto-memory, and a Bash tool that
/// runs in Claude Code's sandbox with no network or does not run.
const SANDBOX_SETTINGS: &str = r#"{"autoMemoryEnabled":false,"sandbox":{"enabled":true,"failIfUnavailable":true,"autoAllowBashIfSandboxed":true,"allowUnsandboxedCommands":false,"network":{"allowedDomains":[],"strictAllowlist":true}}}"#;

/// What a Claude Code stream remembers between lines.
#[derive(Debug, Clone, Default)]
pub struct ClaudeStreamState {
    /// The path each unanswered edit or write names, by its tool use id.
    edits: BTreeMap<String, String>,
    /// The failure the result line named, when it named one.
    error: Option<String>,
}

impl ClaudeStreamState {
    /// The failure the stream's result line named, when it named one.
    ///
    /// Implements: rust-harnesses/claude-stream-events
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
}

/// Builds Claude Code's arguments for one headless run.
///
/// Implements: rust-harnesses/claude-arguments
#[must_use]
pub fn claude_args(sandbox: bool, bare: bool, model: Option<&str>, prompt: &str) -> Vec<String> {
    let settings = if sandbox { SANDBOX_SETTINGS } else { SETTINGS };
    let mut args: Vec<String> = BASE_ARGS
        .iter()
        .chain([&settings])
        .map(|argument| (*argument).to_owned())
        .collect();
    if let Some(model) = trimmed_non_blank(model) {
        args.push("--model".to_owned());
        args.push(model.to_owned());
    }
    if bare {
        args.push("--bare".to_owned());
    }
    args.push("--".to_owned());
    args.push(prompt.to_owned());
    args
}

/// Returns a string trimmed when it is set and not blank.
fn trimmed_non_blank(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

/// Chooses claude's program from the setting or the default.
///
/// Implements: rust-harnesses/claude-binary
#[must_use]
pub fn resolve_claude_binary(setting: Option<&str>) -> String {
    trimmed_non_blank(setting)
        .unwrap_or(DEFAULT_PROGRAM)
        .to_owned()
}

/// Turns one Claude Code stdout line into the core events it implies.
///
/// Implements: rust-harnesses/claude-stream-events
#[must_use]
pub fn claude_line_events(
    line: &str,
    project_root: &str,
    state: &mut ClaudeStreamState,
) -> Vec<Event> {
    stream::events(line, project_root, state)
}
