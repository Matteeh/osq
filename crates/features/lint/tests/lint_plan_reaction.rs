//! Proves a delivered `plan_ran` event lints a planned change once.

mod support;

#[path = "../src/lint/plan_run.rs"]
#[allow(
    dead_code,
    reason = "this target uses only the clock helpers of the included module"
)]
mod plan_run_source;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use osq_core::event::{
    AutoSteerOutcome, Envelope, Event, Nullable, PlanLintOutcome, PlanLintedData, PlanRanData,
    PlanRunOutcome,
};
use osq_core::{Command, Feature, FeatureError, Invocation, Output, event_line, parse_event_line};
use osq_feature_lint::LintFeature;
use osq_kernel_loop::run_command;
use osq_kernel_storage::{
    PlanRunRecord, append_line, change_folder_seal, read_plan_run_record, timestamp_ms,
    write_plan_run,
};

use support::{fixture, scratch, tree, write};

/// The change every row lints.
const CHANGE: &str = "openspec/changes/001-clean";

/// The change's proposal file, relative to the project root.
const PROPOSAL: &str = "openspec/changes/001-clean/proposal.md";

/// The change's change-level event stream, relative to the project root.
const EVENTS: &str = "openspec/changes/001-clean/.run/events/change.jsonl";

/// The plan-run record, relative to the change folder.
const RECORD: &str = ".run/plan-run.md";

/// The proposal text that lints red with no `## Surface` section.
const RED_PROPOSAL: &str = "---\nverify: cargo test -p delta\n---\n## Goal\n\nSum a list.\n";

/// One row of "A planned change is linted once".
struct Row {
    /// The scratch folder's name.
    name: &'static str,
    /// The event's outcome.
    outcome: PlanRunOutcome,
    /// Whether the plan holds a proposal with no `## Surface` section.
    red: bool,
    /// The event's changed paths.
    changed: &'static [&'static str],
}

/// Every row, in the scenario's order.
const ROWS: [Row; 4] = [
    Row {
        name: "planned_clean",
        outcome: PlanRunOutcome::Planned,
        red: false,
        changed: &["proposal.md", "tasks/1.md"],
    },
    Row {
        name: "planned_red",
        outcome: PlanRunOutcome::Planned,
        red: true,
        changed: &["proposal.md"],
    },
    Row {
        name: "unchanged_clean",
        outcome: PlanRunOutcome::Unchanged,
        red: false,
        changed: &["proposal.md"],
    },
    Row {
        name: "failed_clean",
        outcome: PlanRunOutcome::Failed,
        red: false,
        changed: &["proposal.md"],
    },
];

/// A feature that appends one `plan_ran` line to the change's event stream.
struct EmitFeature {
    /// The line to append.
    line: String,
}

impl Feature for EmitFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "emit"
    }

    /// The feature's one command.
    fn commands(&self) -> Vec<Command> {
        vec![Command::new("emit", "append one plan_ran line", "")]
    }

    /// Appends the line to the change's event stream.
    ///
    /// # Errors
    ///
    /// Returns no error; a folder or append failure panics the test.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let path = invocation.root.join(EVENTS);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("the event folder is created");
        }
        append_line(&path, &self.line).expect("the line appends");
        Ok(Output::text(""))
    }
}

/// Proves the first delivery finishes the record and records `plan_linted`,
/// and the second changes neither.
///
/// Covers: rust-lint/a-planned-change-is-linted-once
#[test]
fn a_planned_change_is_linted_once() {
    for row in &ROWS {
        one_row(row);
    }
}

/// Proves one row of "A planned change is linted once".
fn one_row(row: &Row) {
    let root = scratch_copy(row.name);
    if row.red {
        write(&root, PROPOSAL, RED_PROPOSAL);
    }
    let change = root.join(CHANGE);
    write_plan_run(&change, &running_record()).expect("the running record is written");
    let record_path = change.join(RECORD);
    let before = fs::read(&record_path).expect("the running record reads");
    let line = plan_ran_line(row);

    let first = deliver(&root, &line);
    assert_eq!(first.result, Ok(Output::text("")));
    assert_eq!(first.failures, Vec::new());

    let after_first = fs::read(&record_path).expect("the record reads");
    let linted_first = linted(&root);
    match (row.outcome, row.red) {
        (PlanRunOutcome::Planned, false) => {
            let record = read_plan_run_record(&change).expect("the record parses");
            assert_eq!(record.outcome, AutoSteerOutcome::Ready);
            assert_eq!(record.changed, changed_paths(row));
            assert_eq!(record.pid, None);
            assert_eq!(record.hash.as_deref(), Some(seal(&change).as_str()));
            assert_eq!(record.detail, None);
            assert!(timestamp_ms(&record.at).is_some(), "the record's at reads");
            assert_eq!(linted_first.len(), 1);
            assert_eq!(linted_first[0].outcome, PlanLintOutcome::Ready);
            assert_eq!(linted_first[0].errors, Vec::<String>::new());
        }
        (PlanRunOutcome::Planned, true) => {
            let record = read_plan_run_record(&change).expect("the record parses");
            assert_eq!(record.outcome, AutoSteerOutcome::LintRed);
            assert_eq!(record.changed, changed_paths(row));
            assert_eq!(record.pid, None);
            assert_eq!(record.hash.as_deref(), Some(seal(&change).as_str()));
            assert!(timestamp_ms(&record.at).is_some(), "the record's at reads");
            assert_eq!(linted_first.len(), 1);
            assert_eq!(linted_first[0].outcome, PlanLintOutcome::LintRed);
            assert_eq!(linted_first[0].errors.len(), 1);
            assert!(
                linted_first[0].errors[0].starts_with("proposal.md needs a ## Surface section:"),
                "the error names the missing section"
            );
            assert_eq!(
                record.detail,
                Some(format!("- {}", linted_first[0].errors[0]))
            );
        }
        _ => {
            assert_eq!(after_first, before, "the running record is unchanged");
            assert_eq!(linted_first, Vec::<PlanLintedData>::new());
        }
    }

    let second = deliver(&root, &line);
    assert_eq!(second.result, Ok(Output::text("")));
    assert_eq!(second.failures, Vec::new());
    assert_eq!(
        fs::read(&record_path).expect("the record reads"),
        after_first,
        "the second delivery leaves the record alone"
    );
    assert_eq!(
        linted(&root),
        linted_first,
        "the second delivery writes no plan_linted line"
    );
}

/// Proves the record's fixed UTC form across era, leap-year and month edges.
///
/// Covers: rust-lint/a-planned-change-is-linted-once
#[test]
fn utc_text_for_fixed_times() {
    let rows: [(i64, &str); 16] = [
        (-62_162_121_600_000, "0000-02-29T00:00:00.000Z"),
        (-62_162_035_200_001, "0000-02-29T23:59:59.999Z"),
        (-62_162_035_200_000, "0000-03-01T00:00:00.000Z"),
        (-62_135_596_800_000, "0001-01-01T00:00:00.000Z"),
        (-59_006_316_303_211, "0100-03-01T12:34:56.789Z"),
        (-49_539_254_400_001, "0400-02-29T23:59:59.999Z"),
        (-11_670_998_400_000, "1600-02-29T00:00:00.000Z"),
        (-1, "1969-12-31T23:59:59.999Z"),
        (0, "1970-01-01T00:00:00.000Z"),
        (951_804_428_009, "2000-02-29T06:07:08.009Z"),
        (1_709_208_000_000, "2024-02-29T12:00:00.000Z"),
        (1_735_689_599_999, "2024-12-31T23:59:59.999Z"),
        (1_735_689_600_000, "2025-01-01T00:00:00.000Z"),
        (1_792_231_200_000, "2026-10-17T10:00:00.000Z"),
        (13_574_563_200_000, "2400-02-29T00:00:00.000Z"),
        (253_402_300_799_999, "9999-12-31T23:59:59.999Z"),
    ];
    for (ms, expected) in rows {
        assert_eq!(plan_run_source::format_utc(ms), expected, "{ms}");
    }
    let before = elapsed_ms();
    let now = plan_run_source::now_ms();
    let after = elapsed_ms();
    assert!(before <= now && now <= after, "the clock is UTC now");
}

/// Runs `emit` with the lint feature, delivering its events.
fn deliver(root: &Path, line: &str) -> osq_kernel_loop::CommandRun {
    let features: Vec<Box<dyn Feature>> = vec![
        Box::new(EmitFeature {
            line: line.to_owned(),
        }),
        Box::new(LintFeature),
    ];
    run_command(&features, &Invocation::new(root, "emit", Vec::new()))
}

/// A fresh scratch copy of the lint fixture project.
fn scratch_copy(name: &str) -> PathBuf {
    let root = scratch(name);
    for (path, bytes) in tree(&fixture()) {
        write(&root, &path, bytes);
    }
    root
}

/// The `running` record every row starts from.
fn running_record() -> PlanRunRecord {
    PlanRunRecord {
        outcome: AutoSteerOutcome::Running,
        changed: Vec::new(),
        at: String::from("2026-11-21T10:00:00.000Z"),
        pid: Some(std::process::id()),
        hash: None,
        detail: None,
    }
}

/// The `plan_ran` line one row appends.
fn plan_ran_line(row: &Row) -> String {
    let envelope = Envelope {
        timestamp: String::from("2026-11-21T10:00:00.000Z"),
        event: Event::PlanRan(PlanRanData {
            outcome: row.outcome,
            harness: String::from("pi"),
            model: Nullable(Some(String::from("deepseek-v4.1-flash"))),
            duration: serde_json::Number::from(12),
            exit_code: Nullable(Some(0)),
            changed: changed_paths(row),
            output: None,
        }),
    };
    event_line(&envelope)
}

/// One row's changed paths as owned strings.
fn changed_paths(row: &Row) -> Vec<String> {
    row.changed.iter().map(|path| (*path).to_owned()).collect()
}

/// The `plan_linted` events of a root's change stream, in file order.
fn linted(root: &Path) -> Vec<PlanLintedData> {
    let text = fs::read_to_string(root.join(EVENTS)).unwrap_or_default();
    text.lines()
        .filter_map(|line| parse_event_line(line).ok())
        .filter_map(|envelope| match envelope.event {
            Event::PlanLinted(data) => Some(data),
            _ => None,
        })
        .collect()
}

/// The change folder's seal text.
fn seal(change: &Path) -> String {
    change_folder_seal(change)
        .expect("the change seals")
        .as_str()
        .to_owned()
}

/// The current time as epoch milliseconds, for the clock's bounds.
fn elapsed_ms() -> i64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the epoch");
    i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
}
