//! Proves an archive command naming a missing path stops without running.

mod reseal;
mod support;

#[path = "../src/verify/named.rs"]
mod source_named;

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use support::{fixture, run, scratch, tree};

/// The fixture change every scratch copy holds.
const FOLDER: &str = "007-sample";

/// The fixture change folder relative to a project root.
const CHANGE: &str = "openspec/changes/007-sample";

/// The archived folder relative to a project root.
const ARCHIVED: &str = "openspec/changes/archive/007-sample";

/// Where a scenario row sets its command.
#[derive(Clone, Copy)]
enum Place {
    /// The second task's `verify`.
    Task,
    /// The proposal's `verify`.
    Verify,
    /// The proposal's `check`.
    Check,
}

/// One row of the missing-path table in "Command that names a missing path".
struct Row {
    /// The scratch copy's suffix.
    name: &'static str,
    /// Where the row sets its command.
    place: Place,
    /// The command the row sets.
    command: &'static str,
    /// The error text after the folder.
    error: &'static str,
    /// The marker's target.
    target: &'static str,
    /// The paths the command names that do not exist.
    missing: &'static [&'static str],
    /// The log the command would have written.
    log: &'static str,
}

/// The failed rows of the missing-path table, in table order.
const ROWS: [Row; 3] = [
    Row {
        name: "task",
        place: Place::Task,
        command: "node verify.cjs gone/b.txt tests/a.txt \"gone/c d.txt\" gone/b.txt",
        error: "verify of task 2 names missing paths: gone/b.txt, gone/c d.txt",
        target: "2",
        missing: &["gone/b.txt", "gone/c d.txt"],
        log: "2-1.log",
    },
    Row {
        name: "verify",
        place: Place::Verify,
        command: "node verify.cjs gone/*.txt",
        error: "change verify names missing paths: gone/*.txt",
        target: "change",
        missing: &["gone/*.txt"],
        log: "change-1.log",
    },
    Row {
        name: "check",
        place: Place::Check,
        command: "node verify.cjs gone/b.txt",
        error: "check names missing paths: gone/b.txt",
        target: "change",
        missing: &["gone/b.txt"],
        log: "change-2.log",
    },
];

/// The last row's command, whose path-shaped tokens all exist or are not paths.
const NAMED_PRESENT: &str = "node verify.cjs tests/*.txt -x/gone a=gone/b /gone/b https://gone/b";

/// Proves every failed row stops with its error, marker and event, running nothing.
///
/// Covers: rust-archive/command-that-names-a-missing-path
#[test]
fn command_that_names_a_missing_path() {
    for row in &ROWS {
        let root = scratch(&format!("verify-missing-{}", row.name));
        let change = root.join(CHANGE);
        write(&root.join("tests/a.txt"), "fixture\n");
        set_command(&change, row);
        reseal::reseal(&change);

        let error = run(&root, &["007"]).expect_err("the missing path stops the archive");

        assert_eq!(
            error.to_string(),
            format!("archive failed: {FOLDER}: {}", row.error)
        );
        let label = label(row.target);
        let expected = marker(row, &label);
        let marker_path = change
            .join(".run/regressed")
            .join(format!("{}.md", row.target));
        assert_eq!(read(&marker_path), expected, "{}: marker", row.name);
        assert_eq!(
            read(&marker_path).lines().nth(4),
            Some(label.as_str()),
            "{}: the marker names what was not run",
            row.name
        );
        assert_events(&change, row);
        assert!(
            !change.join(".run/logs").join(row.log).exists(),
            "{}: no verify record is written",
            row.name
        );
        assert!(change.is_dir(), "{}: the change stays", row.name);
        assert!(
            !change.join(".run/archive-specs.json").exists(),
            "{}: the record is removed",
            row.name
        );
        assert!(
            !root.join("openspec/changes/archive").exists(),
            "{}: nothing is archived",
            row.name
        );
        assert_eq!(
            tree(&root.join("openspec/specs")),
            tree(&fixture().join("openspec/specs")),
            "{}: the living specs are put back",
            row.name
        );
    }
}

/// Proves a command whose path-shaped tokens are present or not paths still runs.
///
/// Covers: rust-archive/command-that-names-a-missing-path
#[test]
fn command_that_names_only_present_paths_archives() {
    let root = scratch("verify-missing-absent");
    let change = root.join(CHANGE);
    write(&root.join("tests/a.txt"), "fixture\n");
    set_field(&change.join("tasks/2.md"), "verify", Some(NAMED_PRESENT));
    reseal::reseal(&change);

    let output = run(&root, &["007"]).expect("the command runs and the change archives");

    assert_eq!(output.text, ARCHIVED);
    let archived = root.join(ARCHIVED);
    assert_eq!(
        read(&archived.join(".run/logs/2-1.log")),
        "",
        "the command runs and writes its log"
    );
    let event = verify_event(&archived.join(".run/events/2.jsonl"), NAMED_PRESENT);
    assert_eq!(event["data"]["command"], NAMED_PRESENT);
}

/// Proves the named-path list and its missing subset follow every token rule.
///
/// Covers: rust-archive/command-that-names-a-missing-path
#[test]
fn named_paths_follow_the_token_rules() {
    assert_eq!(
        source_named::list("node verify.cjs gone/b.txt tests/a.txt \"gone/c d.txt\" gone/b.txt"),
        ["gone/b.txt", "tests/a.txt", "gone/c d.txt", "gone/b.txt"]
    );
    assert_eq!(
        source_named::list(NAMED_PRESENT),
        ["tests/*.txt"],
        "options, assignments, absolute paths and URLs are not named paths"
    );
    assert_eq!(
        source_named::list("node 'two words/x'"),
        ["two words/x"],
        "single quotes keep one token"
    );
    assert_eq!(
        source_named::list("node \"\""),
        Vec::<String>::new(),
        "an empty quoted token is not a path"
    );
    assert_eq!(
        source_named::list("node a\\b"),
        ["a\\b"],
        "a backslash separates a path"
    );
    assert_eq!(
        source_named::list("node git+ssh://host/x"),
        Vec::<String>::new(),
        "a URL scheme may hold a plus"
    );
    assert_eq!(
        source_named::list("node git_ssh://host/x"),
        ["git_ssh://host/x"],
        "an underscore ends the scheme"
    );
    assert_eq!(
        source_named::list("node 1://host/x"),
        ["1://host/x"],
        "a scheme starts with a letter"
    );
    assert_eq!(
        source_named::list("node ://host/x"),
        ["://host/x"],
        "an empty scheme is not a URL"
    );
    assert_eq!(
        source_named::list("node\u{feff}a/b"),
        ["a/b"],
        "the byte order mark separates tokens"
    );
    assert_eq!(
        source_named::list("node\t  a/b  "),
        ["a/b"],
        "runs of whitespace separate tokens"
    );
}

/// Proves a missing path is listed once and a present glob is not missing.
///
/// Covers: rust-archive/command-that-names-a-missing-path
#[test]
fn missing_paths_are_listed_once() {
    let root = scratch("verify-missing-list");
    write(&root.join("tests/a.txt"), "fixture\n");

    assert_eq!(
        source_named::missing(
            &root,
            "node verify.cjs gone/b.txt tests/a.txt gone/b.txt gone/*.txt tests/*.txt"
        ),
        ["gone/b.txt", "gone/*.txt"]
    );
}

/// The sentence a marker uses for a target.
///
/// Covers: rust-archive/command-that-names-a-missing-path
fn label(target: &str) -> String {
    if target == "change" {
        "Archive-time change-level verification not run; verify names paths that do not exist:"
            .to_owned()
    } else {
        format!(
            "Archive-time task {target} verification not run; verify names paths that do not exist:"
        )
    }
}

/// The whole marker text a failed row leaves.
///
/// Covers: rust-archive/command-that-names-a-missing-path
fn marker(row: &Row, label: &str) -> String {
    let command = serde_json::to_string(row.command).expect("the command is JSON");
    let mut text = format!("---\nreason: verify_path_missing\ncommand: {command}\n---\n{label}\n");
    for path in row.missing {
        text.push_str("- ");
        text.push_str(path);
        text.push('\n');
    }
    text
}

/// Proves the row's last event and its absent exit code and duration.
///
/// Covers: rust-archive/command-that-names-a-missing-path
fn assert_events(change: &Path, row: &Row) {
    let events = events(
        &change
            .join(".run/events")
            .join(format!("{}.jsonl", row.target)),
    );
    let last = events.last().expect("the regressed event is appended");
    assert_eq!(last["type"], "regressed", "{}: regressed", row.name);
    let data = &last["data"];
    assert_eq!(data["task"], row.target);
    assert_eq!(data["reason"], "verify_path_missing");
    assert_eq!(data["command"], row.command);
    assert_eq!(data["missingPaths"], json!(row.missing));
    assert!(data.get("exitCode").is_none(), "{}: no exit code", row.name);
    assert!(data.get("duration").is_none(), "{}: no duration", row.name);
    assert!(
        events
            .iter()
            .all(|event| event["type"] != "verify_ran" || event["data"]["command"] != row.command),
        "{}: the command has no verify_ran event",
        row.name
    );
}

/// Sets the row's command in its task or proposal file.
///
/// Covers: rust-archive/command-that-names-a-missing-path
fn set_command(change: &Path, row: &Row) {
    match row.place {
        Place::Task => set_field(&change.join("tasks/2.md"), "verify", Some(row.command)),
        Place::Verify => set_field(&change.join("proposal.md"), "verify", Some(row.command)),
        Place::Check => set_field(&change.join("proposal.md"), "check", Some(row.command)),
    }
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
