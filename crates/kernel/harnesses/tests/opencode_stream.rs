//! Opencode stream and session export tests: every row of the five tables.

use osq_core::event::{Event, FileChangedData, TextData, TokensData, ToolData, UsageLimitData};
use osq_kernel_harnesses::{OpencodeStreamState, opencode_line_events, opencode_session_remainder};
use serde_json::{Number, json};

/// The captured run stream, committed beside this test.
const RUN_STREAM: &str = include_str!("fixtures/opencode/opencode-run.jsonl");

/// The captured session export, committed beside this test.
const SESSION_EXPORT: &str = include_str!("fixtures/opencode/opencode-export.json");

/// The project root every row uses.
const ROOT: &str = "/work/project";

/// The session id the captured run and export name.
const SESSION_ID: &str = "ses_d5ff54c3affepaTaHwA9dD2ftk";

/// Turns a JSON number text into the number as written.
fn number(text: &str) -> Number {
    serde_json::from_str::<Number>(text).expect("a JSON number")
}

/// Builds a `tool` event.
fn tool(tool: &str, summary: &str) -> Event {
    Event::Tool(ToolData {
        tool: tool.to_owned(),
        summary: summary.to_owned(),
    })
}

/// Builds a `file_changed` event.
fn file_changed(path: &str) -> Event {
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

/// Builds a `tokens` event with every streamed count present.
fn tokens(prompt: u64, candidate: u64, cached: u64, reasoning: u64, cost: Option<Number>) -> Event {
    Event::Tokens(TokensData {
        prompt_tokens: prompt,
        candidate_tokens: candidate,
        total_tokens: Some(prompt + candidate),
        cached_tokens: Some(cached),
        reasoning_tokens: Some(reasoning),
        cost,
        provider: None,
        model: None,
    })
}

/// Builds a `usage_limit` event with no reset time.
fn usage_limit(error: Option<&str>) -> Event {
    Event::UsageLimit(UsageLimitData {
        resets_at: None,
        error: error.map(str::to_owned),
    })
}

/// Runs every line of the captured stream through one state.
fn captured_state() -> OpencodeStreamState {
    let mut state = OpencodeStreamState::default();
    for line in RUN_STREAM.lines() {
        let _ = opencode_line_events(line, ROOT, &mut state);
    }
    state
}

/// Covers: rust-harnesses/captured-opencode-run
#[test]
fn captured_opencode_run() {
    let mut state = OpencodeStreamState::default();
    let mut events = Vec::new();
    for line in RUN_STREAM.lines() {
        events.extend(opencode_line_events(line, ROOT, &mut state));
    }
    let expected = vec![
        tool("read", "a.txt"),
        tokens(9414, 38, 256, 1, Some(number("0.001436268"))),
        tool("write", "b.txt"),
        file_changed("b.txt"),
        tokens(262, 54, 9472, 1, Some(number("0.00010071599999999999"))),
        tool("edit", "b.txt"),
        file_changed("b.txt"),
        tokens(334, 72, 9472, 1, Some(number("0.000122316"))),
        tool("shell", "ls"),
        tokens(168, 37, 9728, 1, Some(number("0.000077184"))),
        text("Done. `b.txt` now contains \"bye\"."),
    ];
    assert_eq!(events, expected, "captured opencode run events");
    assert_eq!(
        state.session_id(),
        Some(SESSION_ID),
        "captured opencode run session id"
    );
}

/// Checks one row of the edge table against a fresh state.
fn check_edge(index: usize, line: &str, expected: &[Event], error: Option<&str>) {
    let mut state = OpencodeStreamState::default();
    let events = opencode_line_events(line, ROOT, &mut state);
    assert_eq!(events.as_slice(), expected, "edge row {index} line {line}");
    assert_eq!(state.error(), error, "edge row {index} error line {line}");
}

/// Covers: rust-harnesses/opencode-lines-at-the-edges
#[test]
fn opencode_edges_skip_non_events() {
    check_edge(1, "   ", &[], None);
    check_edge(2, "not json", &[], None);
    check_edge(3, "[1]", &[], None);
    check_edge(4, r#"{"type":"step_start","part":{}}"#, &[], None);
    check_edge(
        5,
        r#"{"type":"tool_use","part":{"tool":"edit","state":{"status":"error","input":{"path":"a.txt"}}}}"#,
        &[tool("edit", "a.txt")],
        None,
    );
    check_edge(
        6,
        r#"{"type":"tool_use","part":{"tool":"write","state":{"status":"completed","input":{"filePath":"/work/project/src/a.rs"}}}}"#,
        &[tool("write", "src/a.rs"), file_changed("src/a.rs")],
        None,
    );
    check_edge(
        7,
        r#"{"type":"tool_use","part":{"tool":"write","state":{"status":"completed","input":{}}}}"#,
        &[tool("write", "")],
        None,
    );
    check_edge(
        8,
        r#"{"type":"tool_use","part":{"tool":"read","state":{"status":"completed","input":{"path":"a.txt"}}}}"#,
        &[tool("read", "a.txt")],
        None,
    );
    check_edge(
        9,
        r#"{"type":"tool_use","part":{"tool":"grep","state":{"input":{"pattern":"fn main","path":"src"}}}}"#,
        &[tool("grep", "fn main")],
        None,
    );
}

/// Covers: rust-harnesses/opencode-lines-at-the-edges
#[test]
fn opencode_edges_tool_summaries_and_finish() {
    check_edge(
        10,
        r#"{"type":"tool_use","part":{"tool":"glob","state":{"input":{"path":"src"}}}}"#,
        &[tool("glob", "src")],
        None,
    );
    check_edge(
        11,
        r#"{"type":"tool_use","part":{"tool":"bash","state":{"input":{"command":"cat /work/project/a.txt"}}}}"#,
        &[tool("bash", "cat a.txt")],
        None,
    );
    check_edge(
        12,
        r#"{"type":"tool_use","part":{"tool":"todo","state":{"input":{"n":1}}}}"#,
        &[tool("todo", "{\"n\":1}")],
        None,
    );
    check_edge(
        13,
        r#"{"type":"tool_use","part":{"tool":"todo"}}"#,
        &[tool("todo", "{}")],
        None,
    );
    check_edge(14, r#"{"type":"tool_use","part":{"state":{}}}"#, &[], None);
    check_edge(
        15,
        r#"{"type":"step_finish","part":{"tokens":{"input":3,"cache":{"read":2,"write":5}}}}"#,
        &[tokens(3, 0, 7, 0, None)],
        None,
    );
    check_edge(16, r#"{"type":"step_finish","part":{}}"#, &[], None);
    check_edge(17, r#"{"type":"text","part":{"text":""}}"#, &[], None);
    check_edge(
        18,
        r#"{"type":"error","error":{"type":"provider.quota","message":"Monthly quota exceeded"}}"#,
        &[usage_limit(Some("Monthly quota exceeded"))],
        Some("Monthly quota exceeded"),
    );
}

/// Covers: rust-harnesses/opencode-lines-at-the-edges
#[test]
fn opencode_edges_errors() {
    check_edge(
        19,
        r#"{"type":"error","error":{"type":"provider.quota"}}"#,
        &[usage_limit(None)],
        None,
    );
    check_edge(
        20,
        r#"{"type":"error","error":{"type":"unknown","message":"GoUsageLimitError: wait"}}"#,
        &[usage_limit(Some("GoUsageLimitError: wait"))],
        Some("GoUsageLimitError: wait"),
    );
    check_edge(
        21,
        r#"{"type":"error","error":{"type":"unknown","message":"Agent not found: \"x\""}}"#,
        &[],
        Some("Agent not found: \"x\""),
    );
}

/// Covers: rust-harnesses/long-opencode-summaries
#[test]
fn long_opencode_summaries() {
    let long = "a".repeat(70);
    let rows = [
        ("read", "path", json!({"path": long})),
        ("shell", "command", json!({"command": long})),
        ("grep", "pattern", json!({"pattern": long})),
    ];
    let lengths = [70, 60, 60];
    for (index, ((tool_name, field_name, input), length)) in rows.iter().zip(lengths).enumerate() {
        let line = json!({
            "type": "tool_use",
            "part": {"tool": tool_name, "state": {"input": input}},
        })
        .to_string();
        let mut state = OpencodeStreamState::default();
        let events = opencode_line_events(&line, ROOT, &mut state);
        assert_eq!(events.len(), 1, "long summary row {} one event", index + 1);
        match &events[0] {
            Event::Tool(data) => {
                assert_eq!(
                    data.summary.chars().count(),
                    length,
                    "long summary row {} tool {} field {}",
                    index + 1,
                    tool_name,
                    field_name
                );
                assert!(
                    data.summary.chars().all(|character| character == 'a'),
                    "long summary row {} keeps only the a's",
                    index + 1
                );
            }
            other => panic!(
                "long summary row {} expected a tool event, got {other:?}",
                index + 1
            ),
        }
    }
}

/// Covers: rust-harnesses/remainder-of-the-captured-session
#[test]
fn remainder_of_the_captured_session() {
    let state = captured_state();
    let remainder =
        opencode_session_remainder(SESSION_EXPORT, &state).expect("a captured session remainder");
    assert_eq!(remainder.prompt_tokens, 781, "captured remainder prompt");
    assert_eq!(
        remainder.candidate_tokens, 25,
        "captured remainder candidate"
    );
    assert_eq!(
        remainder.total_tokens,
        Some(806),
        "captured remainder total"
    );
    assert_eq!(
        remainder.cached_tokens,
        Some(9728),
        "captured remainder cached"
    );
    assert_eq!(
        remainder.reasoning_tokens,
        Some(1),
        "captured remainder reasoning"
    );
    assert_eq!(remainder.provider, None, "captured remainder provider");
    assert_eq!(remainder.model, None, "captured remainder model");
    let cost = remainder
        .cost
        .as_ref()
        .and_then(Number::as_f64)
        .expect("captured remainder cost");
    assert!(
        (cost - 0.000_133_084).abs() < 0.000_000_000_001,
        "captured remainder cost {cost} is within 1e-12 of 0.000133084"
    );
}

/// Covers: rust-harnesses/remainders-at-the-edges
#[test]
fn remainders_at_the_edges() {
    let mut state = OpencodeStreamState::default();
    let _ = opencode_line_events(
        r#"{"type":"step_finish","part":{"cost":0.5,"tokens":{"input":10,"output":2,"reasoning":1,"cache":{"read":4,"write":0}}}}"#,
        ROOT,
        &mut state,
    );
    let rows: Vec<(&str, Option<Event>)> = vec![
        (
            r#"{"info":{"cost":0.75,"tokens":{"input":15,"output":3,"reasoning":1,"cache":{"read":4,"write":2}}}}"#,
            Some(tokens(
                5,
                1,
                2,
                0,
                Some(Number::from_f64(0.25).expect("a finite cost")),
            )),
        ),
        (
            r#"{"info":{"cost":0.25,"tokens":{"input":4,"output":3,"reasoning":0,"cache":{"read":1,"write":0}}}}"#,
            Some(tokens(
                0,
                1,
                0,
                0,
                Some(Number::from_f64(0.0).expect("a finite cost")),
            )),
        ),
        (
            r#"{"info":{"cost":0.5,"tokens":{"input":10,"output":2,"reasoning":1,"cache":{"read":4,"write":0}}}}"#,
            None,
        ),
        (r#"{"info":{"cost":0.75}}"#, None),
        (r#"{"info":[]}"#, None),
        ("{}", None),
        ("not json", None),
    ];
    for (index, (export, expected)) in rows.iter().enumerate() {
        let result = opencode_session_remainder(export, &state);
        match expected {
            Some(Event::Tokens(expected_data)) => {
                let data = result.expect("an expected remainder");
                assert_eq!(
                    data,
                    *expected_data,
                    "remainder row {} export {}",
                    index + 1,
                    export
                );
            }
            None => assert_eq!(
                result,
                None,
                "remainder row {} export {} is none",
                index + 1,
                export
            ),
            Some(_) => panic!("remainder row {} expected a tokens event", index + 1),
        }
    }
}
