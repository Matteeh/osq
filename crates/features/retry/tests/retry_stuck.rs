//! Proves a task that fails the same way twice is marked stuck, not retried.

mod support;

use std::fs;
use std::path::PathBuf;

use osq_core::event::{DeadData, DeadReason, Event, FailureReason, RetryData};
use osq_core::{Envelope, Feature, Reaction, event_line, parse_event_line};
use osq_feature_retry::RetryFeature;
use osq_kernel_storage::change_folder_seal;
use support::{change_folder, scratch, tree, write};

/// The dead event's timestamp.
const DEAD_AT: &str = "2026-11-02T10:00:00.000Z";

/// The past timestamp the provider row uses.
const PAST: &str = "2020-01-01T00:00:00.000Z";

/// The approval time every project records.
const APPROVED_AT: &str = "2026-11-01T00:00:00.000Z";

/// A retained fingerprint.
const AA: Option<&str> = Some("sha256:aa");

/// Another retained fingerprint.
const BB: Option<&str> = Some("sha256:bb");

/// An empty retained fingerprint.
const EMPTY: Option<&str> = Some("");

/// No retained fingerprint.
const NONE: Option<&str> = None;

/// A scratch project holding the approved change `001-a`.
struct Project {
    /// The scratch project root.
    root: PathBuf,
    /// The change folder `001-a`.
    change: PathBuf,
}

/// What one row of the table expects.
#[derive(Clone, Copy)]
enum Expected {
    /// The task is marked stuck.
    Stuck,
    /// Every file keeps its bytes.
    Kept,
    /// The task is retried to this retained marker with this attempt.
    Retried {
        /// The marker the active one is renamed to.
        file: &'static str,
        /// The next attempt's number.
        attempt: u64,
    },
}

/// One row of "Same failure twice is stuck".
struct Row {
    /// The scratch folder's suffix.
    name: &'static str,
    /// The active marker's reason.
    reason: &'static str,
    /// The dead event's timestamp.
    event_at: &'static str,
    /// The active marker's frontmatter lines.
    frontmatter: &'static str,
    /// The retained markers' names and fingerprints.
    retained: &'static [(&'static str, Option<&'static str>)],
    /// What the row expects.
    expected: Expected,
}

/// Builds an approved `001-a` with the row's active and retained markers.
fn project(row: &Row) -> Project {
    let root = scratch("retry_stuck", row.name);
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
        format!(
            "---\nreason: {}\n{}---\nfailed\n",
            row.reason, row.frontmatter
        ),
    );
    for (name, fingerprint) in row.retained {
        let field = fingerprint.map_or_else(String::new, |value| format!("fingerprint: {value}\n"));
        write(
            &change,
            &format!(".run/dead/{name}"),
            format!("---\nreason: verify_red\n{field}---\nfailed\n"),
        );
    }
    write(
        &change,
        ".run/events/1.jsonl",
        format!(
            "{}\n",
            event_line(&Envelope {
                timestamp: row.event_at.to_owned(),
                event: Event::Dead(DeadData {
                    task: "1".to_owned(),
                    reason: dead_reason(row.reason),
                }),
            })
        ),
    );
    let seal = change_folder_seal(&change).expect("the change folder seals");
    write(&change, ".run/approved", format!("{}\n", seal.as_str()));
    Project { root, change }
}

/// The dead reason a marker reason names, or `verify_red` for any other one.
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

/// The dead event a row delivers.
fn envelope(row: &Row) -> Envelope {
    Envelope {
        timestamp: row.event_at.to_owned(),
        event: Event::Dead(DeadData {
            task: "1".to_owned(),
            reason: dead_reason(row.reason),
        }),
    }
}

/// Runs the feature's reaction for one event on the project's change.
fn react(
    project: &Project,
    envelope: &Envelope,
) -> Result<osq_core::Output, osq_core::FeatureError> {
    RetryFeature.react(&Reaction::new(&project.root, &project.change, envelope))
}

/// The lines of the task's event stream that rust-core accepts.
fn events(project: &Project) -> Vec<Envelope> {
    fs::read_to_string(project.change.join(".run/events/1.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| parse_event_line(line).ok())
        .collect()
}

/// The last retry event's payload, or none without one.
fn last_retry(project: &Project) -> Option<RetryData> {
    events(project)
        .into_iter()
        .rev()
        .find_map(|envelope| match envelope.event {
            Event::Retry(data) => Some(data),
            _ => None,
        })
}

/// Asserts the project marked task `1` stuck with the row's fingerprint.
fn assert_stuck(
    project: &Project,
    row: &Row,
    before: &std::collections::BTreeMap<String, Vec<u8>>,
) {
    let marker = format!(
        "---\nreason: {}\n{}stuck: true\n---\nfailed\n",
        row.reason, row.frontmatter
    );
    assert_eq!(
        fs::read_to_string(project.change.join(".run/dead/1.md")).expect("the marker reads"),
        marker,
        "{}: stuck marker",
        row.name
    );
    let events = events(project);
    assert!(
        events
            .iter()
            .all(|envelope| !matches!(envelope.event, Event::Retry(_))),
        "{}: no retry event",
        row.name
    );
    match &events.last().expect("the stream has an event").event {
        Event::Stuck(data) => {
            assert_eq!(data.task, "1", "{}: stuck task", row.name);
            assert_eq!(data.fingerprint, "sha256:aa", "{}: fingerprint", row.name);
        }
        other => panic!("{}: the last event is {other:?}, not stuck", row.name),
    }
    assert_retained(project, row, before);
}

/// Asserts the project retried task `1` to the row's retained marker.
fn assert_retried(project: &Project, row: &Row, file: &str, attempt: u64) {
    assert!(!project.change.join(".run/dead/1.md").exists(), "1.md");
    assert!(
        project.change.join(format!(".run/dead/{file}")).is_file(),
        "{}: {file}",
        row.name
    );
    let retry = last_retry(project).expect("the stream ends with a retry");
    assert_eq!(retry.target, "1", "{}: target", row.name);
    assert_eq!(
        retry.reason,
        failure_reason(row.reason),
        "{}: reason",
        row.name
    );
    assert_eq!(retry.attempt, attempt, "{}: attempt", row.name);
    assert_eq!(retry.automatic, Some(true), "{}: automatic", row.name);
}

/// Asserts every retained marker keeps the bytes it had before the reaction.
fn assert_retained(
    project: &Project,
    row: &Row,
    before: &std::collections::BTreeMap<String, Vec<u8>>,
) {
    let after = tree(&project.change);
    for (name, _) in row.retained {
        let path = format!(".run/dead/{name}");
        assert_eq!(
            after.get(&path),
            before.get(&path),
            "{}: {name} keeps its bytes",
            row.name
        );
    }
}

/// The first five rows of "Same failure twice is stuck".
fn rows() -> Vec<Row> {
    vec![
        Row {
            name: "same",
            reason: "verify_red",
            event_at: DEAD_AT,
            frontmatter: "fingerprint: sha256:aa\n",
            retained: &[("1.1.md", AA)],
            expected: Expected::Stuck,
        },
        Row {
            name: "different",
            reason: "verify_red",
            event_at: DEAD_AT,
            frontmatter: "fingerprint: sha256:aa\n",
            retained: &[("1.1.md", BB)],
            expected: Expected::Retried {
                file: "1.2.md",
                attempt: 3,
            },
        },
        Row {
            name: "highest-different",
            reason: "verify_red",
            event_at: DEAD_AT,
            frontmatter: "fingerprint: sha256:aa\n",
            retained: &[("1.1.md", AA), ("1.2.md", BB)],
            expected: Expected::Retried {
                file: "1.3.md",
                attempt: 4,
            },
        },
        Row {
            name: "highest-by-number",
            reason: "verify_red",
            event_at: DEAD_AT,
            frontmatter: "fingerprint: sha256:aa\n",
            retained: &[("1.2.md", AA), ("1.10.md", BB)],
            expected: Expected::Retried {
                file: "1.11.md",
                attempt: 12,
            },
        },
        Row {
            name: "highest-matches",
            reason: "verify_red",
            event_at: DEAD_AT,
            frontmatter: "fingerprint: sha256:aa\n",
            retained: &[("1.2.md", BB), ("1.10.md", AA)],
            expected: Expected::Stuck,
        },
    ]
}

/// The last five rows of "Same failure twice is stuck".
fn last_rows() -> Vec<Row> {
    vec![
        Row {
            name: "other-task",
            reason: "verify_red",
            event_at: DEAD_AT,
            frontmatter: "fingerprint: sha256:aa\n",
            retained: &[("2.1.md", AA)],
            expected: Expected::Retried {
                file: "1.1.md",
                attempt: 2,
            },
        },
        Row {
            name: "no-fingerprint",
            reason: "verify_red",
            event_at: DEAD_AT,
            frontmatter: "",
            retained: &[("1.1.md", NONE)],
            expected: Expected::Retried {
                file: "1.2.md",
                attempt: 3,
            },
        },
        Row {
            name: "empty-fingerprint",
            reason: "verify_red",
            event_at: DEAD_AT,
            frontmatter: "fingerprint: \"\"\n",
            retained: &[("1.1.md", EMPTY)],
            expected: Expected::Retried {
                file: "1.2.md",
                attempt: 3,
            },
        },
        Row {
            name: "already-stuck",
            reason: "verify_red",
            event_at: DEAD_AT,
            frontmatter: "fingerprint: sha256:aa\nstuck: true\n",
            retained: &[("1.1.md", AA)],
            expected: Expected::Kept,
        },
        Row {
            name: "provider",
            reason: "provider_unavailable",
            event_at: PAST,
            frontmatter: "fingerprint: sha256:aa\n",
            retained: &[("1.1.md", AA)],
            expected: Expected::Retried {
                file: "1.2.md",
                attempt: 3,
            },
        },
    ]
}

/// Proves every row of the stuck rule and that a second delivery changes nothing.
///
/// Covers: rust-retry/same-failure-twice-is-stuck
#[test]
fn same_failure_twice_is_stuck() {
    for row in rows().into_iter().chain(last_rows()) {
        let project = project(&row);
        let event = envelope(&row);
        let before = tree(&project.change);
        let output =
            react(&project, &event).unwrap_or_else(|error| panic!("{}: {error}", row.name));
        assert_eq!(output.text, "", "{}: the reaction prints nothing", row.name);
        match row.expected {
            Expected::Stuck => assert_stuck(&project, &row, &before),
            Expected::Kept => assert_eq!(
                tree(&project.change),
                before,
                "{}: every file keeps",
                row.name
            ),
            Expected::Retried { file, attempt } => {
                assert_retried(&project, &row, file, attempt);
                assert_retained(&project, &row, &before);
            }
        }
        let first = tree(&project.change);
        let output = react(&project, &event).expect("the second delivery passes over");
        assert_eq!(
            output.text, "",
            "{}: the second delivery prints nothing",
            row.name
        );
        assert_eq!(
            tree(&project.change),
            first,
            "{}: the second delivery writes",
            row.name
        );
    }
}
