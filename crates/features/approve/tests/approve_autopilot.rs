//! Proves the approve feature's autopilot reaction on delivered `plan_linted` events.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use osq_core::event::{AutoSteerOutcome, Envelope, Event, PlanLintOutcome, PlanLintedData};
use osq_core::{
    Command as CoreCommand, EventKind, Feature, FeatureError, Invocation, Output, Reaction,
    event_line,
};
use osq_feature_approve::ApproveFeature;
use osq_kernel_loop::{CommandRun, run_command};
use osq_kernel_storage::{
    AutopilotMarker, AutopilotStop, PlanRunRecord, QueueApproval, QueueApprovalEntry, append_line,
    read_autopilot_marker, timestamp_ms, write_autopilot_marker, write_autopilot_stop,
    write_plan_run, write_queue_approval,
};

use support::{current_seal, exists, scratch, valid_change, write};

/// The one queue item every test approves.
const QUEUE: &str = "## [a] A\n\nDepends on: nothing\n\nA.\n";

/// The change whose delivery is tested.
const FOLDER: &str = "001-a";

/// The change folder's path in the project root.
const CHANGE: &str = "openspec/changes/001-a";

/// The change's change-level event stream.
const EVENTS: &str = "openspec/changes/001-a/.run/events/change.jsonl";

/// The autopilot marker relative to the project root.
const MARKER: &str = "openspec/changes/001-a/.run/autopilot.md";

/// The approval marker relative to the project root.
const APPROVED: &str = "openspec/changes/001-a/.run/approved";

/// The config with autopilot on.
const AUTOPILOT_ON: &str = "[autopilot]\nenabled = true\n";

/// The delta spec for which validation gives a finding.
const INVALID_DELTA: &str = "## MODIFIED Requirements\n\n### Requirement: Missing\n\
The system SHALL miss.\n\n#### Scenario: Missing\n- **WHEN** x\n- **THEN** y\n";

/// A feature that appends one `plan_linted` line to the change's stream.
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
    fn commands(&self) -> Vec<CoreCommand> {
        vec![CoreCommand::new("emit", "append one plan_linted line", "")]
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

/// A feature whose one command does nothing and writes nothing.
struct NoopFeature;

impl Feature for NoopFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "noop"
    }

    /// The feature's one command.
    fn commands(&self) -> Vec<CoreCommand> {
        vec![CoreCommand::new("noop", "do nothing", "")]
    }

    /// Does nothing.
    ///
    /// # Errors
    ///
    /// Returns no error.
    fn run(&self, _invocation: &Invocation) -> Result<Output, FeatureError> {
        Ok(Output::text(""))
    }
}

/// The initial marker before lint reports the plan ready.
fn initial_marker() -> AutopilotMarker {
    AutopilotMarker {
        item: "a".to_owned(),
        queue_approval: "sha256:before".to_owned(),
        created_at: "2026-11-22T09:00:00.000Z".to_owned(),
        planner_started_at: Some("2026-11-22T09:05:00.000Z".to_owned()),
        approved_at: None,
    }
}

/// The base of one scratch project: the valid change, its queue and approval.
struct Built {
    /// The scratch root.
    root: PathBuf,
    /// The queue approval record.
    approval: QueueApproval,
    /// The hash of the one queue item.
    item_hash: String,
}

/// Builds a valid change `001-a`, its queue and its approval record.
fn base(name: &str, config: Option<&str>, delta: Option<&str>) -> Built {
    let root = scratch(&format!("autopilot_{name}"));
    valid_change(&root, FOLDER);
    if let Some(delta) = delta {
        write(&root, &format!("{CHANGE}/specs/alpha/spec.md"), delta);
    }
    write(&root, "openspec/queue.md", QUEUE);
    let entries = osq_kernel_storage::read_queue_entries(&root);
    assert_eq!(entries.len(), 1, "{name}: one queue item");
    let item_hash = entries[0].hash.clone();
    let approval = write_queue_approval(
        &root,
        &[QueueApprovalEntry {
            slug: "a".to_owned(),
            hash: item_hash.clone(),
        }],
        "",
        "2026-11-22T10:00:00.000Z",
    )
    .expect("the queue approval is written");
    if let Some(config) = config {
        write(&root, "osq.toml", config);
    }
    Built {
        root,
        approval,
        item_hash,
    }
}

/// Writes the change's brief with the given YAML queue item text and hash.
fn write_brief(built: &Built, queue_item: &str, queue_hash: Option<&str>) {
    let hash = queue_hash.unwrap_or(&built.item_hash);
    let text = format!(
        "---\nqueue_item: {queue_item}\nqueue_hash: {hash}\nplanner: null\ndate: 2026-11-22\n---\n\nA.\n"
    );
    write(&built.root, &format!("{CHANGE}/brief.md"), text);
}

/// Writes a `ready` plan-run record whose hash is the folder's current seal.
fn write_ready_record(root: &Path) -> String {
    let seal = current_seal(root, FOLDER);
    write_record(root, AutoSteerOutcome::Ready, &seal);
    seal
}

/// Writes one plan-run record.
fn write_record(root: &Path, outcome: AutoSteerOutcome, hash: &str) {
    let record = PlanRunRecord {
        outcome,
        changed: Vec::new(),
        at: "2026-11-22T09:10:00.000Z".to_owned(),
        pid: None,
        hash: Some(hash.to_owned()),
        detail: None,
    };
    write_plan_run(&root.join(CHANGE), &record).expect("the plan-run record is written");
}

/// Writes the initial autopilot marker and returns it.
fn write_initial_marker(root: &Path) -> AutopilotMarker {
    let marker = initial_marker();
    write_autopilot_marker(&root.join(CHANGE), &marker).expect("the marker is written");
    marker
}

/// Writes the common complete setup after the brief is written.
fn finish_setup(built: &Built) -> (AutopilotMarker, String) {
    let seal = write_ready_record(&built.root);
    let marker = write_initial_marker(&built.root);
    (marker, seal)
}

/// One `plan_linted` event line.
fn linted_line(outcome: PlanLintOutcome) -> String {
    let envelope = Envelope {
        timestamp: "2026-11-22T10:00:00.000Z".to_owned(),
        event: Event::PlanLinted(PlanLintedData {
            outcome,
            errors: Vec::new(),
        }),
    };
    event_line(&envelope)
}

/// Runs the emit command through `run_command`, delivering its new event.
fn deliver(root: &Path, line: &str) -> CommandRun {
    let features: Vec<Box<dyn Feature>> = vec![
        Box::new(EmitFeature {
            line: line.to_owned(),
        }),
        Box::new(ApproveFeature),
    ];
    run_command(&features, &Invocation::new(root, "emit", Vec::new()))
}

/// Runs a no-op command so delivery re-reads existing events.
fn deliver_existing(root: &Path) -> CommandRun {
    let features: Vec<Box<dyn Feature>> = vec![Box::new(NoopFeature), Box::new(ApproveFeature)];
    run_command(&features, &Invocation::new(root, "noop", Vec::new()))
}

/// The marker file's bytes, if any.
fn marker_bytes(root: &Path) -> Option<Vec<u8>> {
    fs::read(root.join(MARKER)).ok()
}

/// The current time in epoch milliseconds.
fn elapsed_ms() -> i64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the epoch");
    i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
}

/// The view of one row of "Autopilot approves a ready plan".
enum RowKind {
    /// Every condition holds and the event is `ready`.
    Approved,
    /// The event's outcome is `lint_red`.
    LintRed,
    /// No `osq.toml` exists.
    NoConfig,
    /// An autopilot stop record exists.
    Stopped,
    /// No autopilot marker exists.
    NoMarker,
    /// The plan-run record outcome is `lint_red`.
    RunLintRed,
    /// The plan-run record's hash is not the folder seal.
    WrongHash,
    /// The brief's queue hash is old.
    OldHash,
    /// The brief's queue item is another slug.
    OtherItem,
    /// The change is already approved.
    AlreadyApproved,
}

/// One row of the scenario's table.
struct Row {
    /// The row's name.
    name: &'static str,
    /// What the row changes.
    kind: RowKind,
}

/// Every row of the table.
const ROWS: [Row; 10] = [
    Row {
        name: "approved",
        kind: RowKind::Approved,
    },
    Row {
        name: "lint_red_event",
        kind: RowKind::LintRed,
    },
    Row {
        name: "no_config",
        kind: RowKind::NoConfig,
    },
    Row {
        name: "stopped",
        kind: RowKind::Stopped,
    },
    Row {
        name: "no_marker",
        kind: RowKind::NoMarker,
    },
    Row {
        name: "plan_run_lint_red",
        kind: RowKind::RunLintRed,
    },
    Row {
        name: "wrong_hash",
        kind: RowKind::WrongHash,
    },
    Row {
        name: "old_queue_hash",
        kind: RowKind::OldHash,
    },
    Row {
        name: "other_queue_item",
        kind: RowKind::OtherItem,
    },
    Row {
        name: "already_approved",
        kind: RowKind::AlreadyApproved,
    },
];

/// Proves the reaction lists `plan_linted` and every row of "Autopilot approves
/// a ready plan".
///
/// Covers: rust-approve/autopilot-approves-a-ready-plan
#[test]
fn autopilot_approves_a_ready_plan() {
    assert_eq!(ApproveFeature.reacts_to(), vec![EventKind::PlanLinted]);
    for row in &ROWS {
        one_row(row);
    }
}

/// Prepares one row and runs its first delivery.
fn one_row(row: &Row) {
    let (built, marker, seal, outcome) = prepare_row(row);
    let line = linted_line(outcome);
    let before_time = elapsed_ms();
    let first = deliver(&built.root, &line);
    let after_time = elapsed_ms();
    assert_eq!(
        first.result,
        Ok(Output::text("")),
        "{}: first result",
        row.name
    );
    assert!(
        first.failures.is_empty(),
        "{}: first failures {:?}",
        row.name,
        first.failures
    );
    assert!(
        first.warnings.is_empty(),
        "{}: first warnings {:?}",
        row.name,
        first.warnings
    );
    check_row(row, &built, &marker, &seal, before_time, after_time);
    let marker_after_first = marker_bytes(&built.root);
    let approved_after_first = fs::read(built.root.join(APPROVED)).ok();
    let second = deliver(&built.root, &line);
    assert_eq!(
        second.result,
        Ok(Output::text("")),
        "{}: second result",
        row.name
    );
    assert!(
        second.failures.is_empty(),
        "{}: second failures {:?}",
        row.name,
        second.failures
    );
    assert_eq!(
        marker_bytes(&built.root),
        marker_after_first,
        "{}: second delivery leaves the marker alone",
        row.name
    );
    assert_eq!(
        fs::read(built.root.join(APPROVED)).ok(),
        approved_after_first,
        "{}: second delivery leaves the approval alone",
        row.name
    );
}

/// Writes the files of one row and gives its marker, seal and event outcome.
fn prepare_row(row: &Row) -> (Built, AutopilotMarker, String, PlanLintOutcome) {
    let config = match row.kind {
        RowKind::NoConfig => None,
        _ => Some(AUTOPILOT_ON),
    };
    let built = base(row.name, config, None);
    let queue_item = match row.kind {
        RowKind::OtherItem => "b",
        _ => "a",
    };
    let queue_hash = match row.kind {
        RowKind::OldHash => Some("sha256:old"),
        _ => None,
    };
    write_brief(&built, queue_item, queue_hash);
    let (marker, seal) = finish_setup(&built);
    if matches!(row.kind, RowKind::NoMarker) {
        fs::remove_file(built.root.join(MARKER)).expect("the marker is removed");
    }
    if matches!(row.kind, RowKind::Stopped) {
        write_autopilot_stop(
            &built.root,
            &AutopilotStop {
                reason: "halted".to_owned(),
                item: "x".to_owned(),
                change: None,
                command: "osq retry 001 1".to_owned(),
                at: "2026-11-04T10:00:00.000Z".to_owned(),
                detail: None,
            },
        )
        .expect("the stop record is written");
    }
    match row.kind {
        RowKind::RunLintRed => {
            let seal = current_seal(&built.root, FOLDER);
            write_record(&built.root, AutoSteerOutcome::LintRed, &seal);
        }
        RowKind::WrongHash => write_record(&built.root, AutoSteerOutcome::Ready, "sha256:0"),
        RowKind::AlreadyApproved => {
            write(&built.root, APPROVED, "sha256:1\n");
        }
        _ => {}
    }
    let outcome = match row.kind {
        RowKind::LintRed => PlanLintOutcome::LintRed,
        _ => PlanLintOutcome::Ready,
    };
    (built, marker, seal, outcome)
}

/// Checks the marker and approval after the first delivery of one row.
fn check_row(
    row: &Row,
    built: &Built,
    marker: &AutopilotMarker,
    seal: &str,
    before_time: i64,
    after_time: i64,
) {
    let ApprovedExpectation {
        approved,
        marker_after,
    } = expected_after(row);
    if approved {
        assert_eq!(
            fs::read_to_string(built.root.join(APPROVED)).expect("the approval marker reads"),
            format!("{seal}\n"),
            "{}: the seal",
            row.name
        );
    } else {
        assert_eq!(
            fs::read(built.root.join(APPROVED)).ok(),
            match row.kind {
                RowKind::AlreadyApproved => Some(b"sha256:1\n".to_vec()),
                _ => None,
            },
            "{}: no new approval",
            row.name
        );
    }
    let after = read_autopilot_marker(&built.root.join(CHANGE));
    if marker_after {
        let updated = after.expect("the marker remains");
        let mut expected = marker.clone();
        if approved {
            expected.queue_approval.clone_from(&built.approval.hash);
            expected.approved_at.clone_from(&updated.approved_at);
            let approved_at = updated.approved_at.as_deref().expect("approved_at is set");
            let ms = timestamp_ms(approved_at).expect("approved_at is an ISO time");
            assert!(
                before_time <= ms && ms <= after_time,
                "{}: approved_at is from the reaction clock",
                row.name
            );
        }
        assert_eq!(updated, expected, "{}: marker", row.name);
    } else {
        assert_eq!(after, None, "{}: no marker", row.name);
    }
}

/// What one row expects after the first delivery.
struct ApprovedExpectation {
    /// Whether the change becomes approved.
    approved: bool,
    /// Whether the marker still exists.
    marker_after: bool,
}

/// Reads one row's expectation.
fn expected_after(row: &Row) -> ApprovedExpectation {
    match row.kind {
        RowKind::Approved => ApprovedExpectation {
            approved: true,
            marker_after: true,
        },
        RowKind::NoMarker => ApprovedExpectation {
            approved: false,
            marker_after: false,
        },
        _ => ApprovedExpectation {
            approved: false,
            marker_after: true,
        },
    }
}

/// Proves every row of "Refused autopilot approval keeps the event".
///
/// Covers: rust-approve/refused-autopilot-approval-keeps-the-event
#[test]
fn refused_autopilot_approval_keeps_the_event() {
    let built = base("refused", Some(AUTOPILOT_ON), Some(INVALID_DELTA));
    write_brief(&built, "a", None);
    let (marker, _seal) = finish_setup(&built);
    let expected = ApproveFeature
        .run(&Invocation::new(
            &built.root,
            "approve",
            vec!["001-a".to_owned()],
        ))
        .expect_err("the invalid delta refuses approval");
    let marker_before = marker_bytes(&built.root).expect("the marker exists");
    let line = linted_line(PlanLintOutcome::Ready);
    for delivery in 0..2 {
        let run = deliver(&built.root, &line);
        assert_eq!(
            run.result,
            Ok(Output::text("")),
            "delivery {delivery}: result"
        );
        assert_eq!(run.failures.len(), 1, "delivery {delivery}: one failure");
        let failure = &run.failures[0];
        assert_eq!(failure.feature, "approve", "delivery {delivery}: feature");
        assert_eq!(failure.event, "plan_linted", "delivery {delivery}: event");
        assert_eq!(failure.change, "001-a", "delivery {delivery}: change");
        assert_eq!(
            failure.message,
            expected.to_string(),
            "delivery {delivery}: message"
        );
        assert!(
            !exists(&built.root, APPROVED),
            "delivery {delivery}: no approval"
        );
        assert_eq!(
            marker_bytes(&built.root).expect("the marker remains"),
            marker_before,
            "delivery {delivery}: the marker is put back"
        );
        assert_eq!(
            read_autopilot_marker(&built.root.join(CHANGE)),
            Some(marker.clone()),
            "delivery {delivery}: the marker reads unchanged"
        );
    }
}

/// Proves every row of "Autopilot approval into a worktree".
///
/// Covers: rust-approve/autopilot-approval-into-a-worktree
#[test]
fn autopilot_approval_into_a_worktree() {
    let repo = build_worktree_repo();
    let built = worktree_base(&repo.path);
    let (marker, seal) = finish_setup(&built);
    let line = linted_line(PlanLintOutcome::Ready);
    let first = deliver(&repo.path, &line);
    assert_eq!(first.result, Ok(Output::text("")));
    assert!(
        first.failures.is_empty(),
        "first failures {:?}",
        first.failures
    );
    assert!(
        !repo.path.join(CHANGE).exists(),
        "the checkout holds no change folder"
    );
    let branches = git_output(&repo.path, &["branch", "--list", "osq/001-a"]);
    assert!(!branches.trim().is_empty(), "the branch exists");
    let worktree_change = repo
        .root
        .join("worktrees")
        .join("repo")
        .join("001-a")
        .join(CHANGE);
    assert!(
        worktree_change.is_dir(),
        "the worktree holds the change folder"
    );
    assert_eq!(
        fs::read_to_string(worktree_change.join(".run/approved")).expect("the marker reads"),
        format!("{seal}\n"),
        "the worktree approval marker"
    );
    let after_marker = read_autopilot_marker(&worktree_change).expect("the marker reads");
    assert_eq!(after_marker.item, marker.item);
    assert_eq!(after_marker.queue_approval, built.approval.hash);
    assert_eq!(after_marker.created_at, marker.created_at);
    assert_eq!(after_marker.planner_started_at, marker.planner_started_at);
    assert!(after_marker.approved_at.is_some(), "approved_at is set");
    let marker_bytes = fs::read(worktree_change.join(".run/autopilot.md")).expect("marker bytes");
    let approved_bytes = fs::read(worktree_change.join(".run/approved")).expect("approved bytes");
    let tip = git_output(&repo.path, &["rev-parse", "osq/001-a"]);
    let second = deliver_existing(&repo.path);
    assert_eq!(second.result, Ok(Output::text("")));
    assert!(
        second.failures.is_empty(),
        "second failures {:?}",
        second.failures
    );
    assert_eq!(
        fs::read(worktree_change.join(".run/autopilot.md")).expect("marker bytes"),
        marker_bytes,
        "the worktree marker is unchanged"
    );
    assert_eq!(
        fs::read(worktree_change.join(".run/approved")).expect("approved bytes"),
        approved_bytes,
        "the worktree approval is unchanged"
    );
    assert_eq!(
        git_output(&repo.path, &["rev-parse", "osq/001-a"]),
        tip,
        "the branch tip is unchanged"
    );
}

/// Builds the scratch git repository for the worktree scenario.
struct WorktreeRepo {
    /// The scratch root.
    root: PathBuf,
    /// The repository in the checkout.
    path: PathBuf,
}

/// Builds a scratch git repository with autopilot and version control on.
fn build_worktree_repo() -> WorktreeRepo {
    let root = scratch("autopilot_worktree");
    let path = root.join("repo");
    fs::create_dir_all(path.join("openspec/specs/alpha")).expect("the folders are created");
    let living = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/approve-repo/openspec/specs/alpha/spec.md"),
    )
    .expect("the living spec reads");
    write(&path, "openspec/specs/alpha/spec.md", living);
    let config = format!(
        "[vcs]\nenabled = true\nauthor = \"Osq Bot <bot@example.com>\"\nworktreeRoot = \"{}\"\n\n[autopilot]\nenabled = true\n",
        root.join("worktrees").display()
    );
    write(&path, "osq.toml", config);
    git(&path, &["init", "-q", "-b", "main"]);
    git(&path, &["config", "user.name", "Osq Tester"]);
    git(&path, &["config", "user.email", "tester@example.com"]);
    git(&path, &["config", "commit.gpgsign", "false"]);
    git(&path, &["config", "core.autocrlf", "false"]);
    git(&path, &["add", "-A"]);
    git(&path, &["commit", "-q", "-m", "fixture"]);
    WorktreeRepo { root, path }
}

/// Writes the change, queue, brief, marker and plan-run record in `repo`.
fn worktree_base(repo: &Path) -> Built {
    valid_change(repo, FOLDER);
    write(repo, "openspec/queue.md", QUEUE);
    let entries = osq_kernel_storage::read_queue_entries(repo);
    assert_eq!(entries.len(), 1, "one queue item");
    let item_hash = entries[0].hash.clone();
    let approval = write_queue_approval(
        repo,
        &[QueueApprovalEntry {
            slug: "a".to_owned(),
            hash: item_hash.clone(),
        }],
        "",
        "2026-11-22T10:00:00.000Z",
    )
    .expect("the queue approval is written");
    let built = Built {
        root: repo.to_path_buf(),
        approval,
        item_hash,
    };
    write_brief(&built, "a", None);
    built
}

/// Runs git in `cwd` and gives its stdout.
fn git(cwd: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Runs git in `cwd` and gives its stdout.
fn git_output(cwd: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("git writes text")
}

/// Proves a config that does not load fails the reaction for `approve`.
///
/// Covers: rust-approve/autopilot-approves-a-ready-plan
#[test]
fn config_error_fails_the_reaction() {
    let built = base("config_error", Some("[vcs]\nenabled = \"yes\"\n"), None);
    write_brief(&built, "a", None);
    write_ready_record(&built.root);
    write_initial_marker(&built.root);
    let before = marker_bytes(&built.root);
    let change = built.root.join(CHANGE);
    let envelope = Envelope {
        timestamp: "2026-11-22T10:00:00.000Z".to_owned(),
        event: Event::PlanLinted(PlanLintedData {
            outcome: PlanLintOutcome::Ready,
            errors: Vec::new(),
        }),
    };
    let reaction = Reaction::new(&built.root, &change, &envelope);
    let error = ApproveFeature
        .react(&reaction)
        .expect_err("the config error fails the reaction");
    assert_eq!(
        error.to_string(),
        "approve failed: vcs.enabled must be a boolean"
    );
    assert_eq!(marker_bytes(&built.root), before);
    assert!(!exists(&built.root, APPROVED));
}

/// Proves a trimmed queue item still matches and that each missing file
/// condition writes nothing.
///
/// Covers: rust-approve/autopilot-approves-a-ready-plan
#[test]
fn trimmed_item_and_missing_inputs() {
    let trimmed = base("trimmed_item", Some(AUTOPILOT_ON), None);
    write_brief(&trimmed, "\" a \"", None);
    let (_marker, seal) = finish_setup(&trimmed);
    let first = deliver(&trimmed.root, &linted_line(PlanLintOutcome::Ready));
    assert_eq!(first.result, Ok(Output::text("")));
    assert!(first.failures.is_empty(), "{:?}", first.failures);
    assert_eq!(
        fs::read_to_string(trimmed.root.join(APPROVED)).expect("the seal"),
        format!("{seal}\n")
    );
    let marker = read_autopilot_marker(&trimmed.root.join(CHANGE)).expect("marker");
    assert_eq!(marker.queue_approval, trimmed.approval.hash);
    assert!(marker.approved_at.is_some());

    for (name, scenario) in [
        ("missing_brief", 0_u8),
        ("missing_plan_run", 1),
        ("missing_approval", 2),
    ] {
        let built = base(name, Some(AUTOPILOT_ON), None);
        if scenario != 0 {
            write_brief(&built, "a", None);
        }
        if scenario != 1 {
            write_ready_record(&built.root);
        }
        write_initial_marker(&built.root);
        if scenario == 2 {
            fs::remove_file(built.root.join("openspec/.run/queue-approval.md"))
                .expect("the approval is removed");
        }
        let before = marker_bytes(&built.root);
        let run = deliver(&built.root, &linted_line(PlanLintOutcome::Ready));
        assert_eq!(run.result, Ok(Output::text("")), "{name}");
        assert!(run.failures.is_empty(), "{name}: {:?}", run.failures);
        assert!(!exists(&built.root, APPROVED), "{name}: no approval");
        assert_eq!(
            marker_bytes(&built.root),
            before,
            "{name}: marker unchanged"
        );
    }
}

/// Proves the reaction does nothing for other event kinds and outcomes.
///
/// Covers: rust-approve/autopilot-approves-a-ready-plan
#[test]
fn ignores_other_events() {
    let built = base("other_events", Some(AUTOPILOT_ON), None);
    write_brief(&built, "a", None);
    write_ready_record(&built.root);
    write_initial_marker(&built.root);
    let change = built.root.join(CHANGE);
    let envelope = Envelope {
        timestamp: "2026-11-22T10:00:00.000Z".to_owned(),
        event: Event::Rejected(osq_core::event::RejectedData {
            reason: "no".to_owned(),
        }),
    };
    let reaction = Reaction::new(&built.root, &change, &envelope);
    assert_eq!(ApproveFeature.react(&reaction), Ok(Output::text("")));
    let envelope = Envelope {
        timestamp: "2026-11-22T10:00:00.000Z".to_owned(),
        event: Event::PlanLinted(PlanLintedData {
            outcome: PlanLintOutcome::LintRed,
            errors: vec!["red".to_owned()],
        }),
    };
    let reaction = Reaction::new(&built.root, &change, &envelope);
    assert_eq!(ApproveFeature.react(&reaction), Ok(Output::text("")));
    assert!(!exists(&built.root, APPROVED));
}
