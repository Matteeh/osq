//! Proves the dead reaction retries an eligible death within its budget.

mod support;

use std::fs;
use std::path::PathBuf;

use osq_core::event::{DeadData, DeadReason, Event, FailureReason, RetryData};
use osq_core::{Envelope, Feature, Reaction, event_line, parse_event_line};
use osq_feature_retry::RetryFeature;
use osq_kernel_storage::change_folder_seal;
use support::{change_folder, copy_tree, failed_message, run, scratch, tree, write};

/// The dead event's timestamp.
const DEAD_AT: &str = "2026-11-02T10:00:00.000Z";

/// The approval time every project records.
const APPROVED_AT: &str = "2026-11-01T00:00:00.000Z";

/// Every reason the eligible rows retry.
const ELIGIBLE: [&str; 11] = [
    "verify_red",
    "change_verify_red",
    "undeclared_test_change",
    "verify_path_missing",
    "denied_dependency",
    "vcs_violation",
    "scope_violation",
    "own_folder_path",
    "no_result",
    "crashed",
    "timeout",
];

/// Every reason the ineligible rows pass over.
const INELIGIBLE: [&str; 4] = ["blocked", "baseline_red", "spec_conflict", "not-a-reason"];

/// A scratch project holding the approved change `001-a`.
struct Project {
    /// The scratch project root.
    root: PathBuf,
    /// The change folder `001-a`.
    change: PathBuf,
}

/// Builds an approved `001-a` with a dead task and its event stream.
fn project(
    name: &str,
    reason: &str,
    event_at: &str,
    toml: Option<&str>,
    earlier: &[String],
) -> Project {
    let root = scratch("retry_dead", name);
    if let Some(toml) = toml {
        write(&root, "osq.toml", toml);
    }
    let change = change_folder(&root, "001-a");
    write(&change, "proposal.md", "# 001 a\n");
    write(
        &change,
        "tasks/1.md",
        "---\ntitle: One\nverify: true\n---\n",
    );
    write(
        &change,
        ".run/manifest.json",
        format!("{{\"approvedAt\":\"{APPROVED_AT}\"}}\n"),
    );
    write(
        &change,
        ".run/dead/1.md",
        format!("---\nreason: {reason}\n---\nfailed\n"),
    );
    let mut lines = earlier.to_vec();
    lines.push(event_line(&dead_event(event_at, dead_reason(reason))));
    write(
        &change,
        ".run/events/1.jsonl",
        format!("{}\n", lines.join("\n")),
    );
    let seal = change_folder_seal(&change).expect("the change folder seals");
    write(&change, ".run/approved", format!("{}\n", seal.as_str()));
    Project { root, change }
}

/// A `dead` event for task `1` with the row's reason.
fn dead_event(timestamp: &str, reason: DeadReason) -> Envelope {
    Envelope {
        timestamp: timestamp.to_owned(),
        event: Event::Dead(DeadData {
            task: "1".to_owned(),
            reason,
        }),
    }
}

/// The dead reason a marker reason names, or `verify_red` for an unknown one.
fn dead_reason(reason: &str) -> DeadReason {
    DeadReason::ALL
        .into_iter()
        .find(|candidate| candidate.as_str() == reason)
        .unwrap_or(DeadReason::VerifyRed)
}

/// The failure reason a marker reason names.
fn failure_reason(reason: &str) -> FailureReason {
    FailureReason::ALL
        .into_iter()
        .find(|candidate| candidate.as_str() == reason)
        .expect("the row names a failure reason")
}

/// One `retry` event line for the target `1`.
fn retry_line(timestamp: &str, reason: &str, automatic: Option<bool>) -> String {
    event_line(&Envelope {
        timestamp: timestamp.to_owned(),
        event: Event::Retry(RetryData {
            target: "1".to_owned(),
            reason: failure_reason(reason),
            attempt: 2,
            automatic,
        }),
    })
}

/// An automatic `verify_red` retry line.
fn automatic(timestamp: &str) -> String {
    retry_line(timestamp, "verify_red", Some(true))
}

/// An automatic `provider_unavailable` retry line.
fn provider(timestamp: &str) -> String {
    retry_line(timestamp, "provider_unavailable", Some(true))
}

/// A manual `verify_red` retry line.
fn manual(timestamp: &str) -> String {
    retry_line(timestamp, "verify_red", None)
}

/// Runs the feature's reaction for one event on the project's change.
fn react(
    project: &Project,
    envelope: &Envelope,
) -> Result<osq_core::Output, osq_core::FeatureError> {
    RetryFeature.react(&Reaction::new(&project.root, &project.change, envelope))
}

/// The retry payloads the task's stream holds.
fn retries(project: &Project) -> Vec<RetryData> {
    fs::read_to_string(project.change.join(".run/events/1.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| match parse_event_line(line).ok()?.event {
            Event::Retry(data) => Some(data),
            _ => None,
        })
        .collect()
}

/// The last retry event's payload.
fn last_retry(project: &Project) -> RetryData {
    let mut found = retries(project);
    found.pop().expect("the task's stream ends with a retry")
}

/// Asserts the project retried task `1` with the row's reason.
fn assert_retried(project: &Project, reason: &str) {
    assert!(!project.change.join(".run/dead/1.md").exists(), "1.md");
    assert!(project.change.join(".run/dead/1.1.md").is_file(), "1.1.md");
    let retry = last_retry(project);
    assert_eq!(retry.target, "1", "target");
    assert_eq!(retry.reason, failure_reason(reason), "reason");
    assert_eq!(retry.attempt, 2, "attempt");
    assert_eq!(retry.automatic, Some(true), "automatic");
}

/// Asserts a second delivery of the same event leaves every file alone.
fn assert_stable(project: &Project, envelope: &Envelope) {
    let before = tree(&project.change);
    let output = react(project, envelope).expect("the second delivery passes over");
    assert_eq!(output.text, "", "the second delivery prints nothing");
    assert_eq!(tree(&project.change), before, "the second delivery writes");
}

/// Proves every eligible reason retries once and every other reason passes.
///
/// Covers: rust-retry/eligible-deaths-are-retried-once
#[test]
fn eligible_deaths_are_retried_once() {
    for reason in ELIGIBLE {
        let project = project(&format!("eligible-{reason}"), reason, DEAD_AT, None, &[]);
        let envelope = dead_event(DEAD_AT, dead_reason(reason));
        let output = react(&project, &envelope).unwrap_or_else(|error| panic!("{reason}: {error}"));
        assert_eq!(output.text, "", "{reason}: the reaction prints nothing");
        assert_retried(&project, reason);
        assert_stable(&project, &envelope);
    }
    for reason in INELIGIBLE {
        let project = project(&format!("ineligible-{reason}"), reason, DEAD_AT, None, &[]);
        let envelope = dead_event(DEAD_AT, dead_reason(reason));
        let before = tree(&project.change);
        let output = react(&project, &envelope).unwrap_or_else(|error| panic!("{reason}: {error}"));
        assert_eq!(output.text, "", "{reason}: the reaction prints nothing");
        assert_eq!(tree(&project.change), before, "{reason}: every file keeps");
    }
}

/// One row of "Automatic retries are bounded".
struct Row {
    /// The scratch folder's suffix.
    name: &'static str,
    /// The project's `osq.toml`, or none.
    toml: Option<&'static str>,
    /// The retry lines before the dead event's line.
    earlier: Vec<String>,
    /// Whether the task is retried.
    retried: bool,
    /// Whether the row removes `.run/manifest.json`.
    no_manifest: bool,
    /// Whether the row removes `.run/dead/1.md`.
    no_marker: bool,
}

/// Every row of "Automatic retries are bounded".
fn rows() -> Vec<Row> {
    let mut rows = vec![
        Row {
            name: "spent",
            toml: None,
            earlier: vec![automatic("2026-11-02T09:00:00.000Z")],
            retried: false,
            no_manifest: false,
            no_marker: false,
        },
        Row {
            name: "manual-cutoff",
            toml: None,
            earlier: vec![
                automatic("2026-11-02T09:00:00.000Z"),
                manual("2026-11-02T09:30:00.000Z"),
            ],
            retried: true,
            no_manifest: false,
            no_marker: false,
        },
        Row {
            name: "spent-after-manual",
            toml: None,
            earlier: vec![
                manual("2026-11-02T09:30:00.000Z"),
                automatic("2026-11-02T09:45:00.000Z"),
            ],
            retried: false,
            no_manifest: false,
            no_marker: false,
        },
        Row {
            name: "before-approval",
            toml: None,
            earlier: vec![automatic("2026-10-31T09:00:00.000Z")],
            retried: true,
            no_manifest: false,
            no_marker: false,
        },
        Row {
            name: "provider-only",
            toml: None,
            earlier: vec![provider("2026-11-02T09:00:00.000Z")],
            retried: true,
            no_manifest: false,
            no_marker: false,
        },
    ];
    rows.extend(later_rows());
    rows
}

/// The rows that exercise unreadable lines and the configured budget.
fn later_rows() -> Vec<Row> {
    vec![
        Row {
            name: "unreadable-line",
            toml: None,
            earlier: vec!["not json".to_owned(), automatic("2026-11-02T09:00:00.000Z")],
            retried: false,
            no_manifest: false,
            no_marker: false,
        },
        Row {
            name: "budget-two",
            toml: Some("[gates]\nautoRetries = 2"),
            earlier: vec![automatic("2026-11-02T09:00:00.000Z")],
            retried: true,
            no_manifest: false,
            no_marker: false,
        },
        Row {
            name: "budget-two-spent",
            toml: Some("[gates]\nautoRetries = 2"),
            earlier: vec![
                automatic("2026-11-02T09:00:00.000Z"),
                automatic("2026-11-02T09:30:00.000Z"),
            ],
            retried: false,
            no_manifest: false,
            no_marker: false,
        },
        Row {
            name: "budget-zero",
            toml: Some("[gates]\nautoRetries = 0"),
            earlier: Vec::new(),
            retried: false,
            no_manifest: false,
            no_marker: false,
        },
        Row {
            name: "no-manifest",
            toml: None,
            earlier: vec![automatic("2026-10-31T09:00:00.000Z")],
            retried: false,
            no_manifest: true,
            no_marker: false,
        },
        Row {
            name: "no-marker",
            toml: None,
            earlier: Vec::new(),
            retried: false,
            no_manifest: false,
            no_marker: true,
        },
    ]
}

/// Proves every row of the automatic retry budget.
///
/// Covers: rust-retry/automatic-retries-are-bounded
#[test]
fn automatic_retries_are_bounded() {
    for row in rows() {
        let project = project(
            &format!("bounded-{}", row.name),
            "verify_red",
            DEAD_AT,
            row.toml,
            &row.earlier,
        );
        if row.no_manifest {
            fs::remove_file(project.change.join(".run/manifest.json"))
                .expect("the manifest is removed");
        }
        if row.no_marker {
            fs::remove_file(project.change.join(".run/dead/1.md")).expect("the marker is removed");
        }
        let envelope = dead_event(DEAD_AT, DeadReason::VerifyRed);
        let before = tree(&project.change);
        let output =
            react(&project, &envelope).unwrap_or_else(|error| panic!("{}: {error}", row.name));
        assert_eq!(output.text, "", "{}: the reaction prints nothing", row.name);
        if row.retried {
            assert_retried(&project, "verify_red");
        } else {
            assert_eq!(
                tree(&project.change),
                before,
                "{}: every file keeps",
                row.name
            );
        }
        assert_stable(&project, &envelope);
    }
}

/// Proves a stale approval and a bad config fail the reaction with retry's error.
///
/// Covers: rust-retry/dead-reaction-failures
#[test]
fn dead_reaction_failures() {
    let stale = project("failure-stale", "verify_red", DEAD_AT, None, &[]);
    let tasks = stale.change.join("tasks/1.md");
    let mut text = fs::read_to_string(&tasks).expect("the task reads");
    text.push_str("\nAn unapproved edit.\n");
    fs::write(&tasks, text).expect("the task edit is written");
    let copy = scratch("retry_dead", "failure-stale-copy");
    copy_tree(&stale.root, &copy);
    let expected = run(&copy, ["1", "1"]).expect_err("retry refuses the stale approval");
    let before = tree(&stale.change);
    let error = react(&stale, &dead_event(DEAD_AT, DeadReason::VerifyRed))
        .expect_err("the reaction refuses the stale approval");
    assert_eq!(
        failed_message(error),
        failed_message(expected),
        "the stale refusal equals retry's"
    );
    assert_eq!(
        tree(&stale.change),
        before,
        "the stale refusal writes nothing"
    );

    let bad = project(
        "failure-config",
        "verify_red",
        DEAD_AT,
        Some("[gates]\nautoRetries = -1"),
        &[],
    );
    let expected = osq_kernel_config::load_config(&bad.root)
        .expect_err("the config is refused")
        .to_string();
    let before = tree(&bad.change);
    let error = react(&bad, &dead_event(DEAD_AT, DeadReason::VerifyRed))
        .expect_err("the reaction gives the config error");
    assert_eq!(failed_message(error), expected, "the config error");
    assert_eq!(tree(&bad.change), before, "the config error writes nothing");
}
