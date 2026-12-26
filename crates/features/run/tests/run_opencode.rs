//! Proves the run feature starts opencode when osq.toml names it.

mod support;

use std::path::{Path, PathBuf};

use osq_core::event::{Envelope, Event, parse_event_line};

use support::{FOLDER, TASK};

/// The fake opencode's executable path, made absolute for `opencode.bin`.
fn fake_opencode() -> String {
    support::fixture("fake-opencode")
        .join("run.sh")
        .to_string_lossy()
        .into_owned()
}

/// A fresh committed run fixture configured for opencode in `mode`.
fn repo(name: &str, mode: &str) -> PathBuf {
    let root = support::repo(name);
    let config = format!(
        "[executor]\nharness = \"opencode\"\nmodel = \"a/b\"\n\n[opencode]\nbin = \"{}\"\nvariant = \"high\"\n",
        fake_opencode()
    );
    support::write(&root, "osq.toml", config);
    support::write(&root, "fake-opencode-mode", mode);
    root
}

/// The `.args` file the fake opencode writes beside the project.
fn args_file(root: &Path) -> PathBuf {
    let name = root
        .file_name()
        .expect("the scratch root has a name")
        .to_string_lossy();
    root.parent()
        .expect("the scratch root has a parent")
        .join(format!("{name}.args"))
}

/// The path of one file under the change's `.run` folder.
fn run_path(relative: &str) -> String {
    format!("openspec/changes/{FOLDER}/.run/{relative}")
}

/// The task's event envelopes.
fn events(root: &Path) -> Vec<Envelope> {
    support::read_text(root, &run_path(&format!("events/{TASK}.jsonl")))
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| parse_event_line(line).expect("the event parses"))
        .collect()
}

/// Runs task 1 in `mode`, returning the root and the run's ending or error.
fn run_mode(name: &str, mode: &str) -> (PathBuf, Result<String, String>) {
    let root = repo(name, mode);
    let result = support::run(&root, &[FOLDER, TASK]).map(|output| output.text);
    (root, result.map_err(|error| error.to_string()))
}

/// Proves the arguments, the started event and both token events of one run.
fn assert_args_and_events(root: &Path) {
    let args = std::fs::read_to_string(args_file(root)).expect("the fake writes its arguments");
    let args: Vec<&str> = args.lines().collect();
    assert!(
        args.windows(2).any(|pair| pair == ["--model", "a/b#high"]),
        "the model and variant reach opencode: {args:?}"
    );
    let events = events(root);
    let started = events
        .iter()
        .find_map(|envelope| match &envelope.event {
            Event::Started(data) => Some(data),
            _ => None,
        })
        .expect("a started event");
    assert_eq!(started.harness.as_deref(), Some("opencode"));
    assert_eq!(started.model.as_deref(), Some("a/b"));
    let tokens: Vec<_> = events
        .iter()
        .filter_map(|envelope| match &envelope.event {
            Event::Tokens(data) => Some(data),
            _ => None,
        })
        .collect();
    assert_eq!(tokens.len(), 2, "two tokens events");
    let prompts: Vec<u64> = tokens.iter().map(|data| data.prompt_tokens).collect();
    assert_eq!(prompts, vec![10, 5], "prompt tokens");
    for (token, expected) in tokens.iter().zip([0.5, 0.25]) {
        let cost = token
            .cost
            .as_ref()
            .and_then(serde_json::Number::as_f64)
            .expect("a cost");
        assert!((cost - expected).abs() < 1e-12, "cost {cost}");
    }
}

/// Proves every row of "Run on opencode".
///
/// Covers: rust-run/run-on-opencode
#[test]
fn run_on_opencode() {
    let (done, result) = run_mode("opencode-done", "done");
    assert_eq!(
        result.expect("the done run"),
        format!("Task {TASK} of {FOLDER} done\n")
    );
    assert!(
        support::exists(&done, &run_path(&format!("done/{TASK}"))),
        "the done marker exists"
    );
    assert_args_and_events(&done);

    let (crash, result) = run_mode("opencode-crash", "crash");
    assert_eq!(
        result.expect_err("the crash dies"),
        format!("run failed: task {TASK} of {FOLDER} died: crashed")
    );
    let dead = support::read_text(&crash, &run_path(&format!("dead/{TASK}.md")));
    assert!(dead.starts_with("---\nreason: crashed\n"), "{dead}");
    assert_args_and_events(&crash);

    let (quota, result) = run_mode("opencode-quota", "quota");
    assert_eq!(
        result.expect_err("the quota pauses"),
        format!("run failed: task {TASK} of {FOLDER} paused on a usage limit")
    );
    let paused = support::read_text(&quota, &run_path("paused.md"));
    assert!(paused.ends_with("Monthly quota exceeded\n"), "{paused}");
    for marker in [format!("dead/{TASK}.md"), format!("done/{TASK}")] {
        assert!(
            !support::exists(&quota, &run_path(&marker)),
            "{marker} exists"
        );
    }
    assert_args_and_events(&quota);
}
