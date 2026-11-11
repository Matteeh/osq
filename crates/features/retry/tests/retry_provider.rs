//! Proves a provider death waits and spends its own budget.

mod support;

use std::fs;
use std::path::PathBuf;

use osq_core::event::{DeadData, DeadReason, Event, FailureReason, RetryData};
use osq_core::{Envelope, Feature, Reaction, event_line, parse_event_line};
use osq_feature_retry::RetryFeature;
use osq_kernel_storage::change_folder_seal;
use support::{change_folder, scratch, tree, write};

/// The approval time every project records.
const APPROVED_AT: &str = "2026-11-01T00:00:00.000Z";

/// The pause a future provider death with a 120 second delay writes.
const WAIT_PAUSE: &str = "---\ntask: \"1\"\nuntil: \"2999-01-01T00:02:00.000Z\"\nsource: \"wait\"\n---\nprovider unavailable\n";

/// A pause that already lasts past the row's wait.
const LATER_PAUSE: &str =
    "---\ntask: \"2\"\nuntil: \"2999-06-01T00:00:00.000Z\"\nsource: \"harness\"\n---\nlimit\n";

/// A pause that ends before the row's wait.
const SOONER_PAUSE: &str =
    "---\ntask: \"2\"\nuntil: \"2999-01-01T00:01:00.000Z\"\nsource: \"harness\"\n---\nlimit\n";

/// A scratch project holding the approved change `001-a`.
struct Project {
    /// The scratch project root.
    root: PathBuf,
    /// The change folder `001-a`.
    change: PathBuf,
}

/// Builds an approved `001-a` with a provider death and its event stream.
fn project(name: &str, event_at: &str, toml: Option<&str>, earlier: &[String]) -> Project {
    let root = scratch("retry_provider", name);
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
        "---\nreason: provider_unavailable\n---\nfailed\n",
    );
    let mut lines = earlier.to_vec();
    lines.push(event_line(&Envelope {
        timestamp: event_at.to_owned(),
        event: Event::Dead(DeadData {
            task: "1".to_owned(),
            reason: DeadReason::ProviderUnavailable,
        }),
    }));
    write(
        &change,
        ".run/events/1.jsonl",
        format!("{}\n", lines.join("\n")),
    );
    let seal = change_folder_seal(&change).expect("the change folder seals");
    write(&change, ".run/approved", format!("{}\n", seal.as_str()));
    Project { root, change }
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

/// An automatic `provider_unavailable` retry line.
fn provider(timestamp: &str) -> String {
    retry_line(timestamp, "provider_unavailable", Some(true))
}

/// An automatic `verify_red` retry line.
fn automatic(timestamp: &str) -> String {
    retry_line(timestamp, "verify_red", Some(true))
}

/// A manual `verify_red` retry line.
fn manual(timestamp: &str) -> String {
    retry_line(timestamp, "verify_red", None)
}

/// The dead event a row delivers.
fn envelope(event_at: &str) -> Envelope {
    Envelope {
        timestamp: event_at.to_owned(),
        event: Event::Dead(DeadData {
            task: "1".to_owned(),
            reason: DeadReason::ProviderUnavailable,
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

/// Asserts the project retried task `1` for a provider outage.
fn assert_retried(project: &Project) {
    assert!(!project.change.join(".run/dead/1.md").exists(), "1.md");
    assert!(project.change.join(".run/dead/1.1.md").is_file(), "1.1.md");
    let retry = last_retry(project);
    assert_eq!(retry.target, "1", "target");
    assert_eq!(
        retry.reason,
        FailureReason::ProviderUnavailable,
        "provider reason"
    );
    assert_eq!(retry.attempt, 2, "attempt");
    assert_eq!(retry.automatic, Some(true), "automatic");
}

/// What the row expects its `.run/paused.md` to be afterwards.
#[derive(Clone, Copy)]
enum Pause {
    /// No pause file.
    Absent,
    /// The pause holds this text.
    Text(&'static str),
    /// The pause keeps the bytes it had.
    Keep,
}

/// One row of "Provider deaths wait and have their own budget".
struct Row {
    /// The scratch folder's suffix.
    name: &'static str,
    /// The dead event's timestamp.
    event_at: &'static str,
    /// The project's `osq.toml`, or none.
    toml: Option<&'static str>,
    /// The retry lines before the dead event's line.
    earlier: Vec<String>,
    /// Whether the task is retried.
    retried: bool,
    /// The pause the project starts with.
    existing: Option<&'static str>,
    /// The pause the row expects.
    pause: Pause,
}

/// The past and future event times the rows use.
const PAST: &str = "2020-01-01T00:00:00.000Z";
/// The future event time the waiting rows use.
const FUTURE: &str = "2999-01-01T00:00:00.000Z";

/// Every row of "Provider deaths wait and have their own budget".
fn rows() -> Vec<Row> {
    let mut rows = vec![
        Row {
            name: "past-default",
            event_at: PAST,
            toml: None,
            earlier: Vec::new(),
            retried: true,
            existing: None,
            pause: Pause::Absent,
        },
        Row {
            name: "future-wait",
            event_at: FUTURE,
            toml: Some("[gates]\nproviderRetryDelaySeconds = 120"),
            earlier: Vec::new(),
            retried: true,
            existing: None,
            pause: Pause::Text(WAIT_PAUSE),
        },
        Row {
            name: "past-wait",
            event_at: PAST,
            toml: Some("[gates]\nproviderRetryDelaySeconds = 120"),
            earlier: Vec::new(),
            retried: true,
            existing: None,
            pause: Pause::Absent,
        },
        Row {
            name: "later-pause",
            event_at: FUTURE,
            toml: Some("[gates]\nproviderRetryDelaySeconds = 120"),
            earlier: Vec::new(),
            retried: true,
            existing: Some(LATER_PAUSE),
            pause: Pause::Keep,
        },
        Row {
            name: "sooner-pause",
            event_at: FUTURE,
            toml: Some("[gates]\nproviderRetryDelaySeconds = 120"),
            earlier: Vec::new(),
            retried: true,
            existing: Some(SOONER_PAUSE),
            pause: Pause::Text(WAIT_PAUSE),
        },
    ];
    rows.extend(spent_rows());
    rows
}

/// The rows that spend a provider or another budget before the death.
fn spent_rows() -> Vec<Row> {
    vec![
        Row {
            name: "provider-spent",
            event_at: PAST,
            toml: None,
            earlier: vec![
                provider("2026-11-02T09:00:00.000Z"),
                provider("2026-11-02T09:10:00.000Z"),
                provider("2026-11-02T09:20:00.000Z"),
            ],
            retried: false,
            existing: None,
            pause: Pause::Absent,
        },
        Row {
            name: "manual-cutoff",
            event_at: PAST,
            toml: None,
            earlier: vec![
                provider("2026-11-02T09:00:00.000Z"),
                provider("2026-11-02T09:10:00.000Z"),
                provider("2026-11-02T09:20:00.000Z"),
                manual("2026-11-02T09:30:00.000Z"),
            ],
            retried: true,
            existing: None,
            pause: Pause::Absent,
        },
        Row {
            name: "other-budget",
            event_at: PAST,
            toml: None,
            earlier: vec![
                provider("2026-11-02T09:00:00.000Z"),
                provider("2026-11-02T09:10:00.000Z"),
                automatic("2026-11-02T09:20:00.000Z"),
            ],
            retried: true,
            existing: None,
            pause: Pause::Absent,
        },
        Row {
            name: "provider-zero",
            event_at: PAST,
            toml: Some("[gates]\nproviderRetries = 0"),
            earlier: Vec::new(),
            retried: false,
            existing: None,
            pause: Pause::Absent,
        },
        Row {
            name: "auto-zero",
            event_at: PAST,
            toml: Some("[gates]\nautoRetries = 0"),
            earlier: Vec::new(),
            retried: false,
            existing: None,
            pause: Pause::Absent,
        },
        Row {
            name: "other-spent",
            event_at: PAST,
            toml: None,
            earlier: vec![automatic("2026-11-02T09:00:00.000Z")],
            retried: true,
            existing: None,
            pause: Pause::Absent,
        },
    ]
}

/// Proves every row of the provider budget and its wait.
///
/// Covers: rust-retry/provider-deaths-wait-and-have-their-own-budget
#[test]
fn provider_deaths_wait_and_have_their_own_budget() {
    for row in rows() {
        let project = project(
            &format!("provider-{}", row.name),
            row.event_at,
            row.toml,
            &row.earlier,
        );
        if let Some(existing) = row.existing {
            write(&project.change, ".run/paused.md", existing);
        }
        let dead = envelope(row.event_at);
        let before = tree(&project.change);
        let output = react(&project, &dead).unwrap_or_else(|error| panic!("{}: {error}", row.name));
        assert_eq!(output.text, "", "{}: the reaction prints nothing", row.name);
        if row.retried {
            assert_retried(&project);
        } else {
            assert_eq!(
                tree(&project.change),
                before,
                "{}: every file keeps",
                row.name
            );
        }
        assert_pause(&project, row.pause, row.existing, row.name);
        let first = tree(&project.change);
        react(&project, &dead).expect("the second delivery passes over");
        assert_eq!(
            tree(&project.change),
            first,
            "{}: the second delivery writes",
            row.name
        );
    }
}

/// Asserts the project's `.run/paused.md` is the row's.
fn assert_pause(project: &Project, pause: Pause, existing: Option<&str>, name: &str) {
    let path = project.change.join(".run/paused.md");
    match pause {
        Pause::Absent => assert!(!path.exists(), "{name}: paused absent"),
        Pause::Text(text) => {
            assert_eq!(
                fs::read_to_string(&path).expect("the pause reads"),
                text,
                "{name}: pause"
            );
        }
        Pause::Keep => {
            assert_eq!(
                fs::read_to_string(&path).expect("the pause reads"),
                existing.expect("a kept pause existed"),
                "{name}: pause bytes"
            );
        }
    }
}
