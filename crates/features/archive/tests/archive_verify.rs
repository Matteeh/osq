//! Proves the archive runs and records every task and change verify.

mod reseal;
mod support;

#[path = "../src/verify/excerpt.rs"]
mod source_excerpt;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::Value;

use support::{fixture, run, scratch, tree};

/// The fixture change every scratch copy holds.
const FOLDER: &str = "007-sample";

/// The fixture change folder relative to a project root.
const CHANGE: &str = "openspec/changes/007-sample";

/// The archived folder relative to a project root.
const ARCHIVED: &str = "openspec/changes/archive/007-sample";

/// The verifier the archive scenarios write beside the change.
const VERIFIER: &str = "const fs = require('fs');\n\
const name = process.argv[2];\n\
const merged = fs.existsSync('openspec/specs/gamma/spec.md');\n\
fs.appendFileSync('calls.txt', `${name} ${merged} ${process.env.OSQ_CHANGE}\\n`);\n\
console.log(`ran ${name}`);\n\
process.exit(fs.existsSync(`red-${name}`) ? 1 : 0);\n";

/// One row of the verify-record table in "Archive runs every command in order".
struct RecordRow {
    /// The command the scenario sets.
    command: &'static str,
    /// The log the run writes.
    log: &'static str,
    /// The log's text.
    text: &'static str,
    /// The event file the run appends to.
    events: &'static str,
}

/// Every row of the verify-record table, in table order.
const RECORDS: [RecordRow; 4] = [
    RecordRow {
        command: "node verify.cjs one",
        log: ".run/logs/1-1.log",
        text: "ran one\n",
        events: ".run/events/1.jsonl",
    },
    RecordRow {
        command: "node verify.cjs two",
        log: ".run/logs/2-1.log",
        text: "ran two\n",
        events: ".run/events/2.jsonl",
    },
    RecordRow {
        command: "node verify.cjs change",
        log: ".run/logs/change-1.log",
        text: "ran change\n",
        events: ".run/events/change.jsonl",
    },
    RecordRow {
        command: "node verify.cjs check",
        log: ".run/logs/change-2.log",
        text: "ran check\n",
        events: ".run/events/change.jsonl",
    },
];

/// One row of the red-command table in "Red command stops the archive".
struct RedRow {
    /// The file whose presence makes the command red.
    file: &'static str,
    /// The command's argument and the row's file suffix.
    name: &'static str,
    /// The error text after the folder.
    error: &'static str,
    /// The calls the archive makes, in order.
    calls: &'static [&'static str],
    /// The marker's target.
    target: &'static str,
    /// The marker's log.
    log: &'static str,
}

/// Every row of the red-command table, in table order.
const REDS: [RedRow; 4] = [
    RedRow {
        file: "red-one",
        name: "one",
        error: "verify of task 1 failed",
        calls: &["one"],
        target: "1",
        log: "1-1",
    },
    RedRow {
        file: "red-two",
        name: "two",
        error: "verify of task 2 failed",
        calls: &["one", "two"],
        target: "2",
        log: "2-1",
    },
    RedRow {
        file: "red-change",
        name: "change",
        error: "change verify failed",
        calls: &["one", "two", "change"],
        target: "change",
        log: "change-1",
    },
    RedRow {
        file: "red-check",
        name: "check",
        error: "check failed",
        calls: &["one", "two", "change", "check"],
        target: "change",
        log: "change-2",
    },
];

/// Proves every command runs in order and leaves the table's verify records.
///
/// Covers: rust-archive/archive-runs-every-command-in-order
#[test]
fn archive_runs_every_command_in_order() {
    let root = scratch("verify-order");
    let change = root.join(CHANGE);
    write(&root.join("verify.cjs"), VERIFIER);
    set_verify(&change.join("tasks/1.md"), Some("node verify.cjs one"));
    set_verify(&change.join("tasks/2.md"), Some("node verify.cjs two"));
    set_verify(&change.join("proposal.md"), Some("node verify.cjs change"));
    set_check(&change.join("proposal.md"), Some("node verify.cjs check"));
    reseal::reseal(&change);

    let output = run(&root, &["007"]).expect("the change archives");

    assert_eq!(output.text, ARCHIVED);
    let environment = absolute(&change);
    let expected: Vec<String> = ["one", "two", "change", "check"]
        .iter()
        .map(|name| format!("{name} true {environment}"))
        .collect();
    assert_eq!(calls(&root), expected);
    let archived = root.join(ARCHIVED);
    assert_eq!(read(&archived.join(".run/logs/.gitignore")), "*\n");
    for row in &RECORDS {
        assert_eq!(read(&archived.join(row.log)), row.text, "{}", row.log);
        let event = verify_event(&archived.join(row.events), row.command);
        let data = &event["data"];
        assert_eq!(event["type"], "verify_ran", "{}", row.command);
        assert_eq!(data["command"], row.command);
        assert_eq!(data["exitCode"], 0);
        assert_eq!(data["log"], row.log);
        assert_eq!(data["output"], row.text);
        assert!(data["duration"].is_number(), "{}", row.command);
        assert!(data.get("task").is_none(), "{}", row.command);
    }
    assert_eq!(
        verify_commands(&archived.join(".run/events/1.jsonl")),
        ["node verify.cjs one"]
    );
    assert_eq!(
        verify_commands(&archived.join(".run/events/2.jsonl")),
        ["node verify.cjs two"]
    );
    assert_eq!(
        verify_commands(&archived.join(".run/events/change.jsonl")),
        ["node verify.cjs change", "node verify.cjs check"]
    );
}

/// Proves every red row stops after its last command and leaves its marker.
///
/// Covers: rust-archive/red-command-stops-the-archive
#[test]
fn red_command_stops_the_archive() {
    for row in &REDS {
        let root = scratch(&format!("verify-red-{}", row.name));
        let change = root.join(CHANGE);
        write(&root.join("verify.cjs"), VERIFIER);
        set_verify(&change.join("tasks/1.md"), Some("node verify.cjs one"));
        set_verify(&change.join("tasks/2.md"), Some("node verify.cjs two"));
        set_verify(&change.join("proposal.md"), Some("node verify.cjs change"));
        set_check(&change.join("proposal.md"), Some("node verify.cjs check"));
        reseal::reseal(&change);
        write(&root.join(row.file), "");

        let error = run(&root, &["007"]).expect_err("the red command stops the archive");

        assert_eq!(
            error.to_string(),
            format!("archive failed: {FOLDER}: {}", row.error)
        );
        assert_eq!(
            call_names(&root),
            row.calls,
            "{}: the calls stop after the red command",
            row.name
        );
        let command = format!("node verify.cjs {}", row.name);
        let label = if row.target == "change" {
            "Archive-time change-level verification failed."
        } else {
            "Archive-time task 1 verification failed."
        };
        let label = if row.target == "2" {
            "Archive-time task 2 verification failed."
        } else {
            label
        };
        let expected = format!(
            "---\nreason: verify_red\ncommand: \"{command}\"\nexit_code: 1\n---\n{label}\nran {}\nFull output: .run/logs/{}.log\n",
            row.name, row.log
        );
        let marker = change
            .join(".run/regressed")
            .join(format!("{}.md", row.target));
        assert_eq!(read(&marker), expected, "{}: marker", row.name);
        assert_red_events(&change, row, &command);
        assert!(!change.join(".run/archive-specs.json").exists());
        assert!(!root.join("openspec/changes/archive").exists());
        assert_eq!(
            tree(&root.join("openspec/specs")),
            tree(&fixture().join("openspec/specs")),
            "{}: the living specs are put back",
            row.name
        );
    }
}

/// Proves a timed-out command stops the archive within its timeout.
///
/// Covers: rust-archive/command-that-times-out
#[test]
fn command_that_times_out() {
    let root = scratch("verify-timeout");
    let change = root.join(CHANGE);
    write(
        &root.join("osq.toml"),
        "[timeouts]\nverifyTimeoutSeconds = 1\n",
    );
    set_verify(&change.join("tasks/1.md"), Some("sleep 30"));
    reseal::reseal(&change);

    let started = Instant::now();
    let error = run(&root, &["007"]).expect_err("the command times out");
    let elapsed = started.elapsed();

    assert!(
        elapsed.as_secs() < 20,
        "the archive stops within twenty seconds, took {elapsed:?}"
    );
    assert_eq!(
        error.to_string(),
        format!("archive failed: {FOLDER}: verify of task 1 failed")
    );
    assert_eq!(
        read(&change.join(".run/regressed/1.md")),
        "---\nreason: verify_red\ncommand: \"sleep 30\"\nexit_code: 1\n---\nArchive-time task 1 verification failed.\n(no output)\nFull output: .run/logs/1-1.log\n"
    );
    let events = events(&change.join(".run/events/1.jsonl"));
    let last = events
        .iter()
        .rev()
        .find(|event| event["type"] == "verify_ran")
        .expect("the timed-out run records a verify_ran event");
    assert!(last["data"].get("output").is_none());
    assert_eq!(
        read(&change.join(".run/events/2.jsonl")),
        read(&fixture().join(CHANGE).join(".run/events/2.jsonl"))
    );
}

/// Proves empty verify commands are not run and leave no verify records.
///
/// Covers: rust-archive/empty-commands-are-not-run
#[test]
fn empty_commands_are_not_run() {
    let root = scratch("verify-empty");
    let change = root.join(CHANGE);
    set_verify(&change.join("tasks/1.md"), None);
    set_verify(&change.join("tasks/2.md"), None);
    set_verify(&change.join("proposal.md"), None);
    reseal::reseal(&change);
    fs::remove_file(root.join("verify.cjs")).expect("the verifier is removed");

    let output = run(&root, &["007"]).expect("the change archives");

    assert_eq!(output.text, ARCHIVED);
    let archived = root.join(ARCHIVED);
    assert!(!archived.join(".run/logs").exists());
    let stream = events(&archived.join(".run/events/change.jsonl"));
    assert_eq!(stream.len(), 1, "the change stream holds one line");
    assert_eq!(stream[0]["type"], "archived");
    assert_eq!(
        stream[0]["data"],
        serde_json::json!({"archivePath": ARCHIVED})
    );
}

/// Proves marker excerpts keep the last lines, the failing-tests section and cuts.
///
/// Covers: rust-archive/red-command-stops-the-archive
#[test]
fn marker_excerpts_keep_their_lines() {
    assert_eq!(
        source_excerpt::excerpt_verify_output("alpha\nbeta\ngamma\n", ".run/logs/1-1.log", 2, 400),
        "beta\ngamma\nFull output: .run/logs/1-1.log"
    );
    assert_eq!(
        source_excerpt::excerpt_verify_output(
            "alpha\nbeta\n  ✖ failing tests:\ngamma\n",
            ".run/logs/1-1.log",
            2,
            400
        ),
        "  ✖ failing tests:\ngamma\nFull output: .run/logs/1-1.log"
    );
    assert_eq!(
        source_excerpt::excerpt_verify_output("abcdef\nghijkl\n", ".run/logs/1-1.log", 40, 3),
        "abc… (3 more characters)\nghi… (3 more characters)\nFull output: .run/logs/1-1.log"
    );
    assert_eq!(
        source_excerpt::excerpt_verify_output(" \n\n", ".run/logs/1-1.log", 40, 3),
        "(no output)\nFull output: .run/logs/1-1.log"
    );
}

/// Proves an existing logs ignore file is left as it is.
///
/// Covers: rust-archive/archive-runs-every-command-in-order
#[test]
fn existing_log_gitignore_is_kept() {
    let root = scratch("verify-existing-gitignore");
    write(&root.join(CHANGE).join(".run/logs/.gitignore"), "keep\n");

    run(&root, &["007"]).expect("the change archives");

    assert_eq!(
        read(&root.join(ARCHIVED).join(".run/logs/.gitignore")),
        "keep\n"
    );
}

/// Proves a logs name without digits is not counted as a verify log.
///
/// Covers: rust-archive/archive-runs-every-command-in-order
#[test]
fn non_log_names_do_not_count() {
    let root = scratch("verify-non-log-name");
    write(&root.join(CHANGE).join(".run/logs/1-.log"), "old\n");

    run(&root, &["007"]).expect("the change archives");

    assert_eq!(read(&root.join(ARCHIVED).join(".run/logs/1-1.log")), "");
}

/// Writes one file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent")).expect("the parent exists");
    fs::write(path, text).expect("the file is written");
}

/// Reads one file as UTF-8 text.
fn read(path: &Path) -> String {
    fs::read_to_string(path).expect("the file reads")
}

/// Sets or removes a task's or proposal's `verify` line.
fn set_verify(path: &Path, command: Option<&str>) {
    set_field(path, "verify", command);
}

/// Sets or removes a proposal's `check` line, after its `verify` line.
fn set_check(path: &Path, command: Option<&str>) {
    set_field(path, "check", command);
}

/// Sets or removes one frontmatter field, keeping every other line.
fn set_field(path: &Path, key: &str, value: Option<&str>) {
    let text = read(path);
    let prefix = format!("{key}:");
    let mut lines = Vec::new();
    let mut inserted = false;
    for line in text.lines() {
        if line.starts_with(&prefix) {
            if let Some(value) = value {
                lines.push(format!("{key}: {value}"));
            }
            inserted = true;
            continue;
        }
        lines.push(line.to_owned());
        if key == "check" && !inserted && line.starts_with("verify:") {
            if let Some(value) = value {
                lines.push(format!("{key}: {value}"));
            }
            inserted = true;
        }
    }
    if !inserted && let Some(value) = value {
        lines.push(format!("{key}: {value}"));
    }
    fs::write(path, format!("{}\n", lines.join("\n"))).expect("the field is written");
}

/// The absolute change folder the verifier's `OSQ_CHANGE` holds.
fn absolute(change: &Path) -> String {
    change
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(change))
        .to_string_lossy()
        .into_owned()
}

/// Every line of the copy's `calls.txt`.
fn calls(root: &Path) -> Vec<String> {
    read(&root.join("calls.txt"))
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The command name on every line of the copy's `calls.txt`.
fn call_names(root: &Path) -> Vec<String> {
    calls(root)
        .iter()
        .filter_map(|line| line.split_whitespace().next().map(str::to_owned))
        .collect()
}

/// Every event in one file, in file order.
fn events(path: &Path) -> Vec<Value> {
    read(path)
        .lines()
        .map(|line| serde_json::from_str(line).expect("the event line is JSON"))
        .collect()
}

/// The one `verify_ran` event whose command is `command`.
fn verify_event(path: &Path, command: &str) -> Value {
    events(path)
        .into_iter()
        .find(|event| event["type"] == "verify_ran" && event["data"]["command"] == command)
        .expect("the command's verify_ran event exists")
}

/// Every `verify_ran` event's command in one file, in file order.
fn verify_commands(path: &Path) -> Vec<String> {
    events(path)
        .into_iter()
        .filter(|event| event["type"] == "verify_ran")
        .filter_map(|event| event["data"]["command"].as_str().map(str::to_owned))
        .collect()
}

/// Proves the red row's last two events and their fields.
fn assert_red_events(change: &Path, row: &RedRow, command: &str) {
    let events = events(
        &change
            .join(".run/events")
            .join(format!("{}.jsonl", row.target)),
    );
    let regressed = events.last().expect("the regressed event is appended");
    assert_eq!(regressed["type"], "regressed", "{}: regressed", row.name);
    let data = &regressed["data"];
    assert_eq!(data["task"], row.target);
    assert_eq!(data["reason"], "verify_red");
    assert_eq!(data["exitCode"], 1);
    assert_eq!(data["command"], command);
    assert!(data["duration"].is_number());
    let before = &events[events.len() - 2];
    assert_eq!(before["type"], "verify_ran", "{}: verify_ran", row.name);
    assert_eq!(before["data"]["command"], command);
    assert_eq!(before["data"]["exitCode"], 1);
}
