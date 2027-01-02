//! Claude Code stream tests: the captured run and the lines at the edges.

use osq_core::event::{Event, FileChangedData, TextData, TokensData, ToolData, UsageLimitData};
use osq_kernel_harnesses::{ClaudeStreamState, claude_line_events};
use serde_json::{Number, json};

/// The captured run, committed beside this test.
const RUN: &str = include_str!("fixtures/claude/claude-run.jsonl");

/// The project root every line uses.
const ROOT: &str = "/work/project";

/// Builds a `tool` event.
fn tool(tool: &str, summary: &str) -> Event {
    Event::Tool(ToolData {
        tool: tool.to_owned(),
        summary: summary.to_owned(),
    })
}

/// Builds a `file_changed` event.
fn changed(path: &str) -> Event {
    Event::FileChanged(FileChangedData {
        path: path.to_owned(),
    })
}

/// Builds a `text` event.
fn text(text: &str) -> Event {
    Event::Text(TextData {
        text: text.to_owned(),
    })
}

/// Builds a `tokens` event of `model` from prompt, candidate and cached counts.
fn tokens(model: &str, counts: [u64; 3], reasoning: Option<u64>, cost: Option<&str>) -> Event {
    let [prompt, candidate, cached] = counts;
    Event::Tokens(TokensData {
        prompt_tokens: prompt,
        candidate_tokens: candidate,
        total_tokens: Some(prompt + candidate),
        cached_tokens: Some(cached),
        reasoning_tokens: reasoning,
        cost: cost.map(|cost| serde_json::from_str::<Number>(cost).expect("a JSON number")),
        provider: None,
        model: Some(model.to_owned()),
    })
}

/// Builds a `usage_limit` event.
fn limit(resets_at: Option<&str>) -> Event {
    Event::UsageLimit(UsageLimitData {
        resets_at: resets_at.map(str::to_owned),
        error: None,
    })
}

/// Covers: rust-harnesses/captured-claude-code-run
#[test]
fn captured_claude_code_run() {
    let mut state = ClaudeStreamState::default();
    let events: Vec<Event> = RUN
        .lines()
        .flat_map(|line| claude_line_events(line, ROOT, &mut state))
        .collect();
    assert_eq!(
        events,
        vec![
            tool("Read", "a.txt"),
            tool("Write", "b.txt"),
            changed("b.txt"),
            tool("Edit", "b.txt"),
            changed("b.txt"),
            tool("Bash", "ls"),
            tool("Bash", "git status"),
            text(
                "Done, with one step not completed: the `git status` call was denied by the permission settings, so I didn't retry it.\n\n- `a.txt` contains `hello`.\n- `b.txt` was created with `bye`, then edited to `hi`.\n- `ls` shows `a.txt` and `b.txt`.\n- `git status` was denied."
            ),
            tokens(
                "claude-haiku-5-5",
                [33_657, 636, 28_851],
                Some(57),
                Some("0.00144511")
            ),
        ]
    );
    assert_eq!(state.error(), None);
}

/// Covers: rust-harnesses/claude-code-lines-at-the-edges
#[test]
fn claude_code_lines_at_the_edges() {
    let said = |block: &str| format!(r#"{{"type":"assistant","message":{{"content":[{block}]}}}}"#);
    let rows: Vec<(String, Vec<Event>, Option<&str>)> = vec![
        ("   ".to_owned(), vec![], None),
        ("not json".to_owned(), vec![], None),
        ("[1]".to_owned(), vec![], None),
        (r#"{"type":"assistant"}"#.to_owned(), vec![], None),
        (said(r#"{"type":"text","text":""}"#), vec![], None),
        (said(r#"{"type":"thinking","thinking":"hm"}"#), vec![], None),
        (said(r#"{"type":"tool_use"}"#), vec![], None),
        (
            said(r#"7,{"type":"text","text":"a"},{"type":"text","text":"b"}"#),
            vec![text("a"), text("b")],
            None,
        ),
        (
            said(r#"{"type":"tool_use","name":"Grep","input":{"pattern":"fn main"}}"#),
            vec![tool("Grep", "fn main")],
            None,
        ),
        (
            said(r#"{"type":"tool_use","name":"Glob","input":{"pattern":"/work/project/src/*"}}"#),
            vec![tool("Glob", "src/*")],
            None,
        ),
        (
            said(r#"{"type":"tool_use","name":"Read","input":{}}"#),
            vec![tool("Read", "")],
            None,
        ),
        (
            said(r#"{"type":"tool_use","name":"Todo","input":{"n":1}}"#),
            vec![tool("Todo", r#"{"n":1}"#)],
            None,
        ),
        (
            said(r#"{"type":"tool_use","name":"Todo"}"#),
            vec![tool("Todo", "{}")],
            None,
        ),
        (
            r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"x"}]}}"#
                .to_owned(),
            vec![],
            None,
        ),
        (
            r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","resetsAt":1798916400}}"#.to_owned(),
            vec![],
            None,
        ),
        (
            r#"{"type":"rate_limit_event","rate_limit_info":{"status":"rejected","resetsAt":1798916400}}"#.to_owned(),
            vec![limit(Some("2027-01-02T19:00:00.000Z"))],
            None,
        ),
        (
            r#"{"type":"rate_limit_event","rate_limit_info":{"status":"rejected"}}"#.to_owned(),
            vec![limit(None)],
            None,
        ),
        (
            r#"{"type":"result","subtype":"success","is_error":true,"result":"Not logged in"}"#
                .to_owned(),
            vec![],
            Some("Not logged in"),
        ),
        (
            r#"{"type":"result","subtype":"error_max_turns","is_error":true}"#.to_owned(),
            vec![],
            Some("Claude Code result: error_max_turns"),
        ),
        (
            r#"{"type":"result","subtype":"success","is_error":false,"result":"ok"}"#.to_owned(),
            vec![],
            None,
        ),
        (
            r#"{"type":"result","modelUsage":{"m":{"inputTokens":3,"cacheReadInputTokens":5,"cacheCreationInputTokens":7,"outputTokens":11},"n":4}}"#.to_owned(),
            vec![tokens("m", [15, 11, 5], None, None)],
            None,
        ),
    ];
    for (line, events, error) in rows {
        let mut state = ClaudeStreamState::default();
        assert_eq!(
            claude_line_events(&line, ROOT, &mut state),
            events,
            "{line}"
        );
        assert_eq!(state.error(), error, "{line}");
    }
}

/// Gives the events of one tool call and then of its answer.
fn call(tool: &str, answer: &serde_json::Value) -> Vec<Event> {
    let mut state = ClaudeStreamState::default();
    let said = json!({"type": "assistant", "message": {"content": [
        {"type": "tool_use", "id": "t1", "name": tool, "input": {"file_path": "/work/project/src/a.rs"}}
    ]}});
    let _ = claude_line_events(&said.to_string(), ROOT, &mut state);
    let answered = json!({"type": "user", "message": {"content": [answer]}}).to_string();
    let mut events = claude_line_events(&answered, ROOT, &mut state);
    events.extend(claude_line_events(&answered, ROOT, &mut state));
    events
}

/// Covers: rust-harnesses/files-claude-code-changed
#[test]
fn files_claude_code_changed() {
    let answer = |id: &str, error: bool| json!({"type": "tool_result", "tool_use_id": id, "is_error": error});
    assert_eq!(call("Edit", &answer("t1", false)), [changed("src/a.rs")]);
    assert_eq!(call("Write", &answer("t1", false)), [changed("src/a.rs")]);
    assert_eq!(call("Read", &answer("t1", false)), []);
    assert_eq!(call("Edit", &answer("t1", true)), []);
    assert_eq!(call("Edit", &answer("t2", false)), []);
}

/// Covers: rust-harnesses/long-claude-code-summaries
#[test]
fn long_claude_code_summaries() {
    for (name, field, length) in [
        ("Read", "file_path", 70),
        ("Bash", "command", 60),
        ("Grep", "pattern", 60),
    ] {
        let line = json!({"type": "assistant", "message": {"content": [
            {"type": "tool_use", "name": name, "input": {field: "a".repeat(70)}}
        ]}});
        assert_eq!(
            claude_line_events(&line.to_string(), ROOT, &mut ClaudeStreamState::default()),
            [tool(name, &"a".repeat(length))],
            "{name}"
        );
    }
}
