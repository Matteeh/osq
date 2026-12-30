//! Proves the built binary serves a whole planning session over MCP stdio.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, Stdio};

use serde_json::{Value, json};

/// The path of the built binary under test.
const BINARY: &str = env!("CARGO_BIN_EXE_osq");

/// How many seconds the timeout wrapper gives the server.
const TIMEOUT_SECONDS: &str = "30";

/// The change folder the planning session works in.
const CHANGE: &str = "001-demo";

/// The brief the change holds before it is planned.
const BRIEF: &str = "### Goal\n\nPlan a demo change.\n";

/// The task text written through MCP and read back.
const TASK: &str = "---\ntitle: Demo task\nverify: true\n---\n\n## Acceptance\n\n- [ ] It works.\n";

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Creates a scratch project with a brief and a private home folder.
fn scratch() -> (PathBuf, PathBuf) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("mcp_cli_a_planning_session");
    let _ = fs::remove_dir_all(&base);
    let root = base.join("project");
    let home = base.join("home");
    fs::create_dir_all(&home).expect("the scratch home is created");
    write(&root.join("Cargo.toml"), "[workspace]\nmembers = []\n");
    write(&root.join("src/lib.rs"), "//! Demo.\n");
    write(
        &root
            .join("openspec")
            .join("changes")
            .join(CHANGE)
            .join("brief.md"),
        BRIEF,
    );
    (root, home)
}

/// Builds one `tools/call` message line.
fn call_line(id: u64, name: &str, input: &Value) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": { "name": name, "arguments": input },
    })
    .to_string()
}

/// The messages the whole session sends before reading any answer.
fn messages() -> Vec<String> {
    vec![
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "0" },
            },
        })
        .to_string(),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string(),
        call_line(2, "plan", &json!({ "change": CHANGE })),
        call_line(
            3,
            "read_file",
            &json!({ "change": CHANGE, "path": "plan-prompt.md" }),
        ),
        call_line(
            4,
            "write_file",
            &json!({ "change": CHANGE, "path": "tasks/1.md", "text": TASK }),
        ),
        call_line(
            5,
            "read_file",
            &json!({ "change": CHANGE, "path": "tasks/1.md" }),
        ),
        call_line(
            6,
            "write_file",
            &json!({ "change": CHANGE, "path": "../x.md", "text": "no" }),
        ),
        call_line(7, "lint", &json!({ "change": CHANGE })),
    ]
}

/// The answer with the given id.
fn answer_for(answers: &[Value], id: u64) -> &Value {
    answers
        .iter()
        .find(|answer| answer["id"] == json!(id))
        .unwrap_or_else(|| panic!("no answer for id {id}"))
}

/// The text and failed flag of one tool answer.
fn tool_answer(answer: &Value) -> (&str, bool) {
    let result = &answer["result"];
    let text = result["content"][0]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("answer has no text: {answer}"));
    let failed = result["isError"]
        .as_bool()
        .unwrap_or_else(|| panic!("answer has no isError: {answer}"));
    (text, failed)
}

/// Proves the prompt and task read back as written through the registry tools.
///
/// Covers: rust-cli/a-planning-session
#[test]
fn a_planning_session() {
    let (root, home) = scratch();
    let mut child = ProcessCommand::new("timeout")
        .arg(TIMEOUT_SECONDS)
        .arg(BINARY)
        .arg("mcp")
        .current_dir(&root)
        .env("HOME", &home)
        .env_remove("OSQ_SERVER")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the mcp server starts");
    let mut stdin = child.stdin.take().expect("stdin is piped");
    for line in messages() {
        writeln!(stdin, "{line}").expect("the message is written");
    }
    drop(stdin);
    let output = child.wait_with_output().expect("the mcp server ends");
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "the server ended with {:?}: {stderr}",
        output.status
    );

    let answers: Vec<Value> = stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap_or_else(|error| panic!("{line:?}: {error}")))
        .collect();
    let mut ids: Vec<u64> = answers
        .iter()
        .map(|answer| {
            answer["id"]
                .as_u64()
                .unwrap_or_else(|| panic!("answer has no id: {answer}"))
        })
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7], "one answer for each request");
    assert_eq!(
        answer_for(&answers, 1)["result"]["protocolVersion"],
        json!("2025-11-25")
    );

    let change = root.join("openspec").join("changes").join(CHANGE);
    let prompt =
        fs::read_to_string(change.join("plan-prompt.md")).expect("plan wrote the prompt file");
    assert!(prompt.contains(BRIEF.trim()), "{prompt}");
    let (plan_text, plan_failed) = tool_answer(answer_for(&answers, 2));
    assert!(!plan_failed, "plan failed: {plan_text}");
    let (prompt_text, prompt_failed) = tool_answer(answer_for(&answers, 3));
    assert!(!prompt_failed, "read_file failed: {prompt_text}");
    assert_eq!(prompt_text, prompt, "the prompt reads back as written");

    let (wrote_text, wrote_failed) = tool_answer(answer_for(&answers, 4));
    assert!(!wrote_failed, "write_file failed: {wrote_text}");
    assert_eq!(
        wrote_text,
        format!("wrote tasks/1.md ({} bytes)", TASK.len())
    );
    let (task_text, task_failed) = tool_answer(answer_for(&answers, 5));
    assert!(!task_failed, "read_file failed: {task_text}");
    assert_eq!(task_text, TASK, "the task reads back as written");
    assert_eq!(
        fs::read_to_string(change.join("tasks/1.md")).expect("the task file exists"),
        TASK
    );

    let (outside_text, outside_failed) = tool_answer(answer_for(&answers, 6));
    assert!(outside_failed, "writing outside the folder must fail");
    assert!(outside_text.contains("../x.md"), "{outside_text}");
    assert!(
        !root.join("openspec/changes/x.md").exists(),
        "the file outside the change folder is not written"
    );

    let (lint_text, lint_failed) = tool_answer(answer_for(&answers, 7));
    assert!(lint_failed, "the unfinished plan fails lint");
    assert!(lint_text.contains("proposal.md"), "{lint_text}");
}
