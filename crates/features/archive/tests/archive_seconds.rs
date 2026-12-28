//! Proves the archive records verify durations in seconds with two decimals.

mod reseal;
mod support;

use std::fs;
use std::path::Path;
use std::time::Instant;

use serde_json::Value;

use support::{run, scratch};

/// The fixture change every scratch copy holds.
const CHANGE: &str = "openspec/changes/007-sample";

/// The archived folder relative to a project root.
const ARCHIVED: &str = "openspec/changes/archive/007-sample";

/// One row of the duration table in "Durations in seconds".
struct Row {
    /// The verify command task 1 runs.
    command: &'static str,
    /// Whether the command exits non-zero.
    red: bool,
}

/// Every row of the duration table, in table order.
const ROWS: [Row; 2] = [
    Row {
        command: "sleep 0.3",
        red: false,
    },
    Row {
        command: "sleep 0.3; exit 1",
        red: true,
    },
];

/// Proves the archive's events record seconds rounded to two decimals.
///
/// Covers: rust-archive/durations-in-seconds
#[test]
fn archive_records_durations_in_seconds() {
    for row in &ROWS {
        let label = if row.red { "red" } else { "green" };
        let root = scratch(&format!("archive-seconds-{label}"));
        let change = root.join(CHANGE);
        set_verify(&change.join("tasks/1.md"), row.command);
        reseal::reseal(&change);

        let started = Instant::now();
        let result = run(&root, &["007"]);
        let elapsed = started.elapsed().as_secs_f64();

        let base = if row.red {
            assert!(result.is_err(), "a red verify stops the archive");
            change
        } else {
            result.expect("a green verify archives the change");
            root.join(ARCHIVED)
        };
        let events = events(&base.join(".run/events/1.jsonl"));
        let verify = events
            .iter()
            .rev()
            .find(|event| event["type"] == "verify_ran")
            .expect("the run records a verify_ran event");
        let duration = duration_seconds(&verify["data"]["duration"], elapsed);
        if row.red {
            let regressed = events
                .last()
                .expect("the red run records a regressed event");
            assert_eq!(regressed["type"], "regressed", "{}", row.command);
            let red_duration = duration_seconds(&regressed["data"]["duration"], elapsed);
            assert_eq!(
                red_duration, duration,
                "{}: the regressed event repeats the duration",
                row.command
            );
        }
    }
}

/// Reads every event in one file, in file order.
fn events(path: &Path) -> Vec<Value> {
    read(path)
        .lines()
        .map(|line| serde_json::from_str(line).expect("the event line is JSON"))
        .collect()
}

/// Reads one file as UTF-8 text.
fn read(path: &Path) -> String {
    fs::read_to_string(path).expect("the file reads")
}

/// Sets a task's `verify` line in its frontmatter.
fn set_verify(path: &Path, command: &str) {
    let text = read(path);
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with("verify:") {
            lines.push(format!("verify: {command}"));
        } else {
            lines.push(line.to_owned());
        }
    }
    fs::write(path, format!("{}\n", lines.join("\n"))).expect("the field is written");
}

/// Checks a duration is in seconds, rounded to two decimals and within bounds.
fn duration_seconds(value: &Value, elapsed: f64) -> f64 {
    let number = value.as_f64().expect("the event's duration is a number");
    let text = value.to_string();
    let decimals = text
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    assert!(decimals <= 2, "duration {text} has more than two decimals");
    assert!(
        number >= 0.3,
        "duration {text} is below the command's 0.3 second sleep"
    );
    assert!(
        number <= elapsed + 0.01,
        "duration {text} exceeds the archive's {elapsed} seconds plus 0.01"
    );
    number
}
