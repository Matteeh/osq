//! Proves the run feature starts Claude Code when osq.toml names it.

mod support;

use std::path::PathBuf;

use osq_core::event::{Envelope, Event, parse_event_line};

use support::{FOLDER, TASK};

/// Runs task 1 with the fake Claude Code in `mode`, giving the root and the ending.
fn run_mode(mode: &str) -> (PathBuf, Result<String, String>) {
    let root = support::repo(&format!("claude-{mode}"));
    let bin = support::fixture("fake-claude").join("run.sh");
    support::write(
        &root,
        "osq.toml",
        format!(
            "[executor]\nharness = \"claude\"\nmodel = \"a-model\"\n\n[claude]\nbin = \"{}\"\n",
            bin.display()
        ),
    );
    support::write(&root, "fake-claude-mode", mode);
    let result = support::run(&root, &[FOLDER, TASK]).map(|output| output.text);
    (root, result.map_err(|error| error.to_string()))
}

/// Covers: rust-run/run-on-claude-code
#[test]
fn run_on_claude_code() {
    let state = |path: &str| format!("openspec/changes/{FOLDER}/.run/{path}");
    let (root, result) = run_mode("done");
    assert_eq!(
        result.expect("the run"),
        format!("Task {TASK} of {FOLDER} done\n")
    );
    let args = std::fs::read_to_string(root.with_extension("args")).expect("the arguments");
    assert!(args.contains("\n--model\na-model\n"), "{args}");
    let events: Vec<Envelope> = support::read_text(&root, &state(&format!("events/{TASK}.jsonl")))
        .lines()
        .map(|line| parse_event_line(line).expect("the event parses"))
        .collect();
    assert!(events.iter().any(|envelope| matches!(&envelope.event,
        Event::Started(data) if data.harness.as_deref() == Some("claude")
            && data.model.as_deref() == Some("a-model"))));
    assert!(events.iter().any(|envelope| matches!(&envelope.event,
        Event::Tokens(data) if data.prompt_tokens == 10 && data.model.as_deref() == Some("m"))));

    let (root, result) = run_mode("limit");
    assert_eq!(
        result.expect_err("the limit pauses"),
        format!("run failed: task {TASK} of {FOLDER} paused on a usage limit")
    );
    assert!(support::exists(&root, &state("paused.md")));
    assert!(!support::exists(&root, &state(&format!("dead/{TASK}.md"))));
}
