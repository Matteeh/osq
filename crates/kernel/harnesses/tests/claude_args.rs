//! Claude Code argument and program tests.

use osq_kernel_harnesses::{claude_args, resolve_claude_binary};

/// The prompt every row gives.
const PROMPT: &str = "Do task 1.\nThen exit.";

/// The arguments every row starts with.
const BASE: &[&str] = &[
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

/// The settings of a start without the sandbox.
const OPEN: &str = r#"{"autoMemoryEnabled":false}"#;

/// The settings of a sandboxed start.
const SANDBOXED: &str = r#"{"autoMemoryEnabled":false,"sandbox":{"enabled":true,"failIfUnavailable":true,"autoAllowBashIfSandboxed":true,"allowUnsandboxedCommands":false,"network":{"allowedDomains":[],"strictAllowlist":true}}}"#;

/// One row: sandbox, bare, model and the arguments after the base.
type Row = (bool, bool, Option<&'static str>, &'static [&'static str]);

/// Covers: rust-harnesses/arguments-for-claude-code
#[test]
fn arguments_for_claude_code() {
    let rows: [Row; 6] = [
        (false, false, None, &[OPEN]),
        (true, false, None, &[SANDBOXED]),
        (false, false, Some("   "), &[OPEN]),
        (
            false,
            false,
            Some(" claude-sonnet-5-6 "),
            &[OPEN, "--model", "claude-sonnet-5-6"],
        ),
        (false, true, None, &[OPEN, "--bare"]),
        (
            true,
            true,
            Some("m"),
            &[SANDBOXED, "--model", "m", "--bare"],
        ),
    ];
    for (sandbox, bare, model, after) in rows {
        let expected: Vec<&str> = BASE
            .iter()
            .chain(after)
            .copied()
            .chain(["--", PROMPT])
            .collect();
        assert_eq!(
            claude_args(sandbox, bare, model, PROMPT),
            expected,
            "sandbox {sandbox}, bare {bare}, model {model:?}"
        );
    }
}

/// Covers: rust-harnesses/claude-binary-choice
#[test]
fn claude_binary_choice() {
    for (setting, program) in [
        (None, "claude"),
        (Some(" /opt/claude "), "/opt/claude"),
        (Some("  "), "claude"),
    ] {
        assert_eq!(
            resolve_claude_binary(setting),
            program,
            "setting {setting:?}"
        );
    }
}
