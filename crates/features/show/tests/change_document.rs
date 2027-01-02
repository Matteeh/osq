//! Proves the change operation and its document against TypeScript's goldens.

use std::fs;
use std::path::Path;

use osq_core::{Access, Call, Feature, FeatureError};
use osq_feature_show::ShowFeature;
use osq_kernel_storage::{change_folder_seal, timestamp_ms};
use serde_json::{Value, json};

mod git_repo;
use git_repo::{
    APPROVED, ARCHIVED, HOME_MARKER, Repo, Setup, append, replace_base, scratch, setup,
    spawn_home_child, write,
};

/// The fixed clock every document golden was printed with.
const CLOCK: &str = "2026-10-02T12:00:00.000Z";

/// One fixture row's preparation.
#[derive(Clone, Copy)]
enum Prepare {
    /// A shared git or file setup.
    Git(Setup),
    /// The measured task events and a usage pause.
    Measured,
    /// The brief, prompt, living spec and delta of `review-001`.
    Review,
    /// A planner run that ended with lint errors.
    Planned,
    /// A planner run of a live process.
    Planning,
}

/// One row of "Fixture change documents".
struct DocRow {
    /// The selector passed to the operation.
    input: &'static str,
    /// The golden's file name.
    golden: &'static str,
    /// Whether the row writes `vcs.enabled`.
    vcs: bool,
    /// The row's extra files or git state.
    prepare: Prepare,
}

/// Calls the change operation for one selector.
fn call(root: &Path, selector: &str) -> Result<Value, FeatureError> {
    ShowFeature
        .call(&Call::new(root, "change", json!({ "change": selector })))
        .map(|reply| reply.document)
}

/// Calls the actions operation for one selector.
fn call_actions(root: &Path, selector: &str) -> Result<Value, FeatureError> {
    ShowFeature
        .call(&Call::new(root, "actions", json!({ "change": selector })))
        .map(|reply| reply.document)
}

/// Proves the feature offers the change operation as specified.
///
/// Covers: rust-show/change-operation-offered
#[test]
fn change_operation_offered() {
    let operations = ShowFeature.operations();
    assert_eq!(operations.len(), 3);
    let operation = &operations[0];
    assert_eq!(operation.name, "change");
    assert_eq!(
        operation.summary,
        "One change: its plan, tasks, next step, and review or landing facts"
    );
    assert_eq!(operation.access, Access::Read);
    assert_eq!(operation.path.as_deref(), Some("changes/{change}"));
    assert_eq!(operation.inputs.len(), 1);
    assert_eq!(operation.inputs[0].name, "change");
    assert_eq!(
        operation.inputs[0].description,
        "the change's id or full folder name"
    );
    assert_eq!(operations[2].name, "actions");
}

/// Proves unknown operations and unusable change inputs are refused.
///
/// Covers: rust-show/change-operation-refusals
#[test]
fn change_operation_refusals() {
    let root = scratch("change_document", "refusals");
    let error = ShowFeature
        .call(&Call::new(&root, "changes", json!({})))
        .expect_err("another operation is refused");
    assert!(
        matches!(&error, FeatureError::UnknownOperation { .. }),
        "{error}"
    );
    for input in [json!({}), json!({ "change": 7 })] {
        let error = ShowFeature
            .call(&Call::new(&root, "change", input))
            .expect_err("an input without text change is refused");
        assert!(matches!(&error, FeatureError::Usage { .. }), "{error}");
        assert_eq!(error.to_string(), "usage of change: expected a change");
    }
}

/// Proves missing and ambiguous selectors give the specified errors.
///
/// Covers: rust-show/change-not-found-or-ambiguous
#[test]
fn change_not_found_or_ambiguous() {
    let repo = Repo::new("change_document", "ambiguous", false);
    for folder in [
        "openspec/changes/archive/010-second",
        "openspec/changes/archive/012-both",
        "openspec/changes/rejected/012-both",
    ] {
        write(
            &repo.root.join(folder).join("proposal.md"),
            "---\ntitle: Extra\nverify: node -e \"\"\n---\n## Goal\n\nExtra.\n",
        );
    }
    let rows = [
        ("  ", false, "Change selector is empty"),
        ("099", false, "Change \"099\" was not found"),
        ("active", false, "Change \"active\" was not found"),
        (
            "../001-active",
            false,
            "Change \"../001-active\" was not found",
        ),
        ("10", true, "Change id \"10\" matches 2 preserved folders"),
        (
            "012-both",
            true,
            "Change selector \"012-both\" matches folders in more than one location",
        ),
    ];
    for (input, conflict, text) in rows {
        let error = call(&repo.root, input).expect_err("the selector is refused");
        if conflict {
            assert!(matches!(&error, FeatureError::Conflict { .. }), "{input}");
        } else {
            assert!(matches!(&error, FeatureError::NotFound { .. }), "{input}");
        }
        assert_eq!(error.to_string(), text, "{input}");
    }
    let document = call(&repo.root, "010-archived").expect("the archived change is found");
    assert_eq!(document["folderKey"], json!("010-archived"));
}

/// Proves the actions operation is offered last and refuses unusable inputs.
///
/// Covers: rust-show/actions-operation-offered
#[test]
fn actions_operation_offered() {
    let operations = ShowFeature.operations();
    let operation = operations.last().expect("an operation is offered");
    assert_eq!(operation.name, "actions");
    assert_eq!(operation.summary, "What a person can do with one change");
    assert_eq!(operation.access, Access::Read);
    assert_eq!(operation.path, None);
    assert_eq!(operation.inputs.len(), 1);
    assert_eq!(operation.inputs[0].name, "change");
    assert_eq!(
        operation.inputs[0].description,
        "the change's id or full folder name"
    );

    let root = scratch("change_document", "actions-operation-offered");
    let error = ShowFeature
        .call(&Call::new(&root, "actions", json!({})))
        .expect_err("a missing change is refused");
    assert!(matches!(&error, FeatureError::Usage { .. }), "{error}");
    assert_eq!(error.to_string(), "usage of actions: expected a change");
    let error = call_actions(&root, "099").expect_err("an unknown change is refused");
    assert!(matches!(&error, FeatureError::NotFound { .. }), "{error}");
    assert_eq!(error.to_string(), "Change \"099\" was not found");
}

/// One row of "Actions equal TypeScript's".
struct ActionRow {
    /// The golden's member name.
    name: &'static str,
    /// The selector the operation gets.
    selector: &'static str,
    /// Whether the row writes `vcs.enabled`.
    vcs: bool,
    /// The row's git setup.
    setup: Setup,
    /// The halt markers the row adds.
    halt: Option<Halt>,
}

/// The halt markers a row adds.
#[derive(Clone, Copy)]
enum Halt {
    /// The change regressed and task 2 died.
    Regressed,
    /// The archived change's archive commit failed.
    CommitFailed,
}

/// Builds one actions golden row.
fn action_row(
    name: &'static str,
    selector: &'static str,
    vcs: bool,
    setup: Setup,
    halt: Option<Halt>,
) -> ActionRow {
    ActionRow {
        name,
        selector,
        vcs,
        setup,
        halt,
    }
}

/// The eighteen rows of "Actions equal TypeScript's".
fn action_rows() -> [ActionRow; 18] {
    use Halt::{CommitFailed, Regressed};
    [
        action_row("active", "1", false, Setup::None, None),
        action_row("approved", "002", false, Setup::None, None),
        action_row("running", "003", false, Setup::None, None),
        action_row("dead", "004-dead", false, Setup::None, None),
        action_row("steering", "5", false, Setup::None, None),
        action_row("blocked", "006", false, Setup::None, None),
        action_row("unplanned", "007", false, Setup::None, None),
        action_row("archived", "10", false, Setup::None, None),
        action_row("rejected", "011", false, Setup::None, None),
        action_row("regressed", "2", false, Setup::None, Some(Regressed)),
        action_row("active-vcs", "1", true, Setup::Landed, None),
        action_row("dead-vcs", "4", true, Setup::Landed, None),
        action_row("steering-vcs", "5", true, Setup::Landed, None),
        action_row("unplanned-vcs", "7", true, Setup::Landed, None),
        action_row("landed-vcs", "10", true, Setup::Landed, None),
        action_row("no-branch-vcs", "10", true, Setup::NoBranch, None),
        action_row(
            "unmoved-vcs",
            "10",
            true,
            Setup::Worktree(ARCHIVED, 0),
            None,
        ),
        action_row(
            "commit-failed-vcs",
            "10",
            true,
            Setup::Worktree(ARCHIVED, 0),
            Some(CommitFailed),
        ),
    ]
}

/// Proves every actions document equals TypeScript's golden without `plan`.
///
/// Covers: rust-show/actions-equal-typescript-s
#[test]
fn actions_equal_typescript() {
    if std::env::var_os(HOME_MARKER).is_none() {
        spawn_home_child("actions_equal_typescript");
        return;
    }
    let golden = actions_golden();
    for row in action_rows() {
        let repo = Repo::new("actions_equal_typescript", row.name, row.vcs);
        setup(&repo, row.setup);
        write_halt(&repo, row.halt);
        let actual = call_actions(&repo.root, row.selector)
            .unwrap_or_else(|error| panic!("{}: {error}", row.name));
        let expected = without_plan(golden[row.name].clone());
        assert_eq!(actual, expected, "{}", row.name);
    }
}

/// Writes the halt markers a golden row adds.
fn write_halt(repo: &Repo, halt: Option<Halt>) {
    match halt {
        None => {}
        Some(Halt::Regressed) => {
            let run = repo.root.join(APPROVED).join(".run");
            write(
                &run.join("regressed/change.md"),
                "---\nreason: verify_failed\n---\nred\n",
            );
            write(
                &run.join("dead/2.md"),
                "---\nreason: verify_failed\n---\nred\n",
            );
        }
        Some(Halt::CommitFailed) => {
            let run = repo.base.join("worktree").join(ARCHIVED).join(".run");
            write(
                &run.join("regressed/change.md"),
                "---\nreason: commit_failed\n---\nred\n",
            );
        }
    }
}

/// Reads the actions golden.
fn actions_golden() -> Value {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/actions-golden/actions.json");
    let text = fs::read_to_string(path).expect("the actions golden reads");
    serde_json::from_str(&text).expect("the actions golden parses")
}

/// Removes TypeScript's `plan` actions before comparing.
fn without_plan(mut document: Value) -> Value {
    if let Some(actions) = document["actions"].as_array_mut() {
        actions.retain(|action| action["verb"] != json!("plan"));
    }
    document
}

/// The `osq.toml` enabling git with the osq author.
const VCS_TOML: &str = "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n";
/// The `osq.toml` adding a pi planner.
const VCS_PI_TOML: &str = "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n[planner]\nharness = \"pi\"\nmodel = \"m\"\n";
/// The `osq.toml` adding a planner osq cannot start.
const VCS_CODEX_TOML: &str = "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n[planner]\nharness = \"codex\"\nmodel = \"m\"\n";
/// The `osq.toml` adding a claude planner.
const VCS_CLAUDE_TOML: &str = "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n[planner]\nharness = \"claude\"\nmodel = \"m\"\n";
/// The `osq.toml` naming a pi planner with git off.
const PI_TOML: &str = "[planner]\nharness = \"pi\"\nmodel = \"m\"\n";

/// One row of "When a planner can start".
struct PlannerRow {
    /// The scratch row's name.
    name: &'static str,
    /// The selector the operation gets.
    selector: &'static str,
    /// The change id its commands use.
    id: &'static str,
    /// The root's `osq.toml`.
    config: &'static str,
    /// Whether the change holds `plan-prompt.md`.
    prompt: bool,
    /// The expected verbs.
    verbs: &'static [&'static str],
}

/// Builds one planner offer row.
fn planner_row(
    name: &'static str,
    selector: &'static str,
    id: &'static str,
    config: &'static str,
    prompt: bool,
    verbs: &'static [&'static str],
) -> PlannerRow {
    PlannerRow {
        name,
        selector,
        id,
        config,
        prompt,
        verbs,
    }
}

/// The eight rows of "When a planner can start".
fn planner_rows() -> [PlannerRow; 8] {
    [
        planner_row(
            "active",
            "001-active",
            "001",
            VCS_PI_TOML,
            true,
            &["approve", "plan"],
        ),
        planner_row(
            "unplanned",
            "007-unplanned",
            "007",
            VCS_PI_TOML,
            true,
            &["plan"],
        ),
        planner_row("steering", "005-steering", "005", VCS_PI_TOML, true, &[]),
        planner_row("no-prompt", "007-unplanned", "007", VCS_PI_TOML, false, &[]),
        planner_row("no-planner", "007-unplanned", "007", VCS_TOML, true, &[]),
        planner_row(
            "claude",
            "007-unplanned",
            "007",
            VCS_CLAUDE_TOML,
            true,
            &["plan"],
        ),
        planner_row("codex", "007-unplanned", "007", VCS_CODEX_TOML, true, &[]),
        planner_row("no-vcs", "007-unplanned", "007", PI_TOML, true, &[]),
    ]
}

/// Proves `plan` is offered only when rust-plan would start a planner.
///
/// Covers: rust-show/when-a-planner-can-start
#[test]
fn actions_when_a_planner_can_start() {
    if std::env::var_os(HOME_MARKER).is_none() {
        spawn_home_child("actions_when_a_planner_can_start");
        return;
    }
    for row in planner_rows() {
        let repo = Repo::new("actions_when_a_planner_can_start", row.name, false);
        write(&repo.root.join("osq.toml"), row.config);
        if row.prompt {
            write(
                &repo
                    .root
                    .join("openspec/changes")
                    .join(row.selector)
                    .join("plan-prompt.md"),
                "prompt\n",
            );
        }
        setup(&repo, Setup::Landed);
        let document = call_actions(&repo.root, row.selector)
            .unwrap_or_else(|error| panic!("{}: {error}", row.name));
        let actions = document["actions"].as_array().expect("actions is an array");
        let verbs: Vec<&str> = actions
            .iter()
            .map(|action| action["verb"].as_str().expect("verb is text"))
            .collect();
        assert_eq!(verbs.as_slice(), row.verbs, "{}", row.name);
        if let Some(plan) = actions
            .iter()
            .find(|action| action["verb"] == json!("plan"))
        {
            assert_eq!(
                plan["command"],
                json!(format!("osq plan {} --run", row.id)),
                "{}",
                row.name
            );
            assert_eq!(plan["target"], Value::Null, "{}", row.name);
        }
    }
}

/// One fixture document row.
fn row(input: &'static str, golden: &'static str, vcs: bool, prepare: Prepare) -> DocRow {
    DocRow {
        input,
        golden,
        vcs,
        prepare,
    }
}

/// The fourteen rows of "Fixture change documents".
fn doc_rows() -> [DocRow; 14] {
    [
        row("002", "approved-002.json", false, Prepare::Git(Setup::None)),
        row("003", "running-003.json", false, Prepare::Git(Setup::None)),
        row(
            "004-dead",
            "dead-004.json",
            false,
            Prepare::Git(Setup::None),
        ),
        row(" 5 ", "steering-005.json", false, Prepare::Git(Setup::None)),
        row("006", "blocked-006.json", false, Prepare::Git(Setup::None)),
        row("011", "rejected-011.json", false, Prepare::Git(Setup::None)),
        row("2", "measured-002.json", false, Prepare::Measured),
        row(
            "2",
            "worktree-002.json",
            true,
            Prepare::Git(Setup::Worktree(APPROVED, 1)),
        ),
        row("10", "archived-010.json", false, Prepare::Git(Setup::None)),
        row(
            "10",
            "land-landed-010.json",
            false,
            Prepare::Git(Setup::Landed),
        ),
        row(
            "10",
            "land-no-branch-vcs-010.json",
            true,
            Prepare::Git(Setup::NoBranch),
        ),
        row(
            "10",
            "land-unmoved-010.json",
            true,
            Prepare::Git(Setup::Worktree(ARCHIVED, 0)),
        ),
        row(
            "10",
            "land-two-commits-010.json",
            true,
            Prepare::Git(Setup::Worktree(ARCHIVED, 2)),
        ),
        row(
            "10",
            "land-sync-stopped-010.json",
            false,
            Prepare::Git(Setup::SyncStopped),
        ),
    ]
}

/// The five rows of "Fixture change reviews".
fn review_rows() -> [DocRow; 5] {
    [
        row("1", "active-001.json", false, Prepare::Git(Setup::None)),
        row("001-active", "review-001.json", false, Prepare::Review),
        row(
            "007",
            "unplanned-007.json",
            false,
            Prepare::Git(Setup::None),
        ),
        row("7", "planned-007.json", false, Prepare::Planned),
        row("7", "planning-007.json", false, Prepare::Planning),
    ]
}

/// Proves every fixture review equals its golden.
///
/// Covers: rust-show/fixture-change-reviews
#[test]
fn fixture_change_reviews() {
    if std::env::var_os(HOME_MARKER).is_none() {
        spawn_home_child("fixture_change_reviews");
        return;
    }
    for row in review_rows() {
        let name = row.golden.trim_end_matches(".json");
        let repo = Repo::new("fixture_change_reviews", name, row.vcs);
        prepare(&repo, row.prepare);
        let document =
            call(&repo.root, row.input).unwrap_or_else(|error| panic!("{}: {error}", row.golden));
        let mut actual = normalize(document, &repo.base);
        let review = actual["review"].as_object_mut().expect("a review");
        assert!(review.remove("need").is_some(), "TypeScript has no need");
        let expected = golden(row.golden);
        assert_members(&actual, &expected, row.golden);
    }
}

/// Proves every fixture document equals its golden.
///
/// Covers: rust-show/fixture-change-documents
#[test]
fn fixture_change_documents() {
    if std::env::var_os(HOME_MARKER).is_none() {
        spawn_home_child("fixture_change_documents");
        return;
    }
    for row in doc_rows() {
        let name = row.golden.trim_end_matches(".json");
        let repo = Repo::new("fixture_change_documents", name, row.vcs);
        prepare(&repo, row.prepare);
        let document =
            call(&repo.root, row.input).unwrap_or_else(|error| panic!("{}: {error}", row.golden));
        let actual = normalize(document, &repo.base);
        let expected = golden(row.golden);
        assert_members(&actual, &expected, row.golden);
    }
}

/// Proves the document's fallbacks for planner, brief, rejection and title.
///
/// Covers: rust-show/change-document-fallbacks
#[test]
fn change_document_fallbacks() {
    let repo = Repo::new("change_document", "fallbacks", false);
    let active = repo.root.join("openspec/changes/001-active");
    write(
        &active.join("brief.md"),
        "---\nplanner: claude\n---\nText.\n",
    );
    write(
        &active.join(".run/manifest.json"),
        "{\"planner\":\"codex\"}\n",
    );
    let active_doc = call(&repo.root, "001-active").expect("the active change is read");
    assert_eq!(active_doc["planner"], json!("codex"));
    assert_eq!(active_doc["brief"], json!("Text.\n"));

    let rejected = repo.root.join("openspec/changes/rejected/011-rejected");
    fs::remove_file(rejected.join(".run/events/change.jsonl"))
        .expect("the rejection event is removed");
    write(
        &rejected.join(".run/rejected.md"),
        "---\nreason: From the marker\ntimestamp: 2026-10-06T10:00:00.000Z\n---\nFrom the marker.\n",
    );
    let rejected_doc = call(&repo.root, "011").expect("the rejected change is read");
    assert_eq!(
        rejected_doc["rejection"],
        json!({
            "reason": "From the marker",
            "timestamp": "2026-10-06T10:00:00.000Z"
        })
    );

    let untitled = repo.root.join("openspec/changes/020-no-title");
    write(
        &untitled.join("proposal.md"),
        "---\nverify: node --test tests/a.test.ts\n---\n## Goal\n\nNo title.\n",
    );
    let untitled_doc = call(&repo.root, "020-no-title").expect("the untitled change is read");
    assert_eq!(untitled_doc["title"], json!("020-no-title"));

    write(
        &rejected.join(".run/rejected.md"),
        "---\nreason: From the marker\n---\nFrom the marker.\n",
    );
    let untimed = call(&repo.root, "011").expect("the rejected change is read");
    assert_eq!(untimed["rejection"], Value::Null);
}

/// Proves an unreadable lock and a future lock keep the running task running.
///
/// Covers: rust-show/running-task-without-a-readable-lock
#[test]
fn running_task_without_a_readable_lock() {
    let repo = Repo::new("change_document", "running_lock", false);
    let lock = repo
        .root
        .join("openspec/changes/003-running/.run/running/1.pid");
    write(&lock, "4242");
    let document = call(&repo.root, "003-running").expect("the running change is read");
    let task = &document["tasks"][0];
    assert_eq!(task["state"], json!("running"));
    assert_eq!(task["runningStart"], Value::Null);
    assert_eq!(task["runningElapsedSeconds"], Value::Null);

    write(&lock, "{\"pid\":4242,\"startedAt\":4922899200000}\n");
    let document = call(&repo.root, "003-running").expect("the running change is read");
    let task = &document["tasks"][0];
    assert_eq!(task["state"], json!("running"));
    assert_eq!(task["runningStart"], json!("2126-01-01T00:00:00.000Z"));
    assert_eq!(task["runningElapsedSeconds"], json!(0));
}

/// Proves a planned change's run record and prompt readiness.
///
/// Covers: rust-show/fixture-change-documents
#[test]
fn change_document_plan_run() {
    let repo = Repo::new("change_document", "plan_run", false);
    let folder = repo.root.join("openspec/changes/007-unplanned");
    write(&folder.join("plan-prompt.md"), "prompt\n");
    write(
        &folder.join(".run/plan-run.md"),
        &format!(
            "---\noutcome: running\nchanged: []\nat: 2026-10-02T09:30:00.000Z\npid: {}\n---\n",
            std::process::id()
        ),
    );
    let running = call(&repo.root, "007").expect("the planned change is read");
    assert_eq!(
        running["planRun"],
        json!({
            "outcome": "running",
            "startedAt": "2026-10-02T09:30:00.000Z",
            "detail": null
        })
    );
    assert_eq!(running["planHandoff"]["promptReady"], json!(true));

    let hash = change_folder_seal(&folder).expect("the change folder is sealed");
    write(
        &folder.join(".run/plan-run.md"),
        &format!(
            "---\noutcome: lint_red\nchanged:\n  - tasks/1.md\nat: 2026-10-02T09:30:00.000Z\nhash: \"{}\"\n---\n- tasks/1.md: verify is the planning sentinel\n",
            hash.as_str()
        ),
    );
    let planned = call(&repo.root, "007").expect("the planned change is read");
    assert_eq!(
        planned["planRun"],
        json!({
            "outcome": "lint_red",
            "startedAt": null,
            "detail": "- tasks/1.md: verify is the planning sentinel"
        })
    );
}

/// Applies one row's extra files or git state.
fn prepare(repo: &Repo, prepare: Prepare) {
    match prepare {
        Prepare::Git(setup_kind) => setup(repo, setup_kind),
        Prepare::Measured => measured(repo),
        Prepare::Review => review(repo),
        Prepare::Planned => planned(repo),
        Prepare::Planning => planning(repo),
    }
}

/// Adds `review-001`'s brief, prompt, living spec and delta spec.
fn review(repo: &Repo) {
    let change = repo.root.join("openspec/changes/001-active");
    write(
        &change.join("brief.md"),
        "---\nplanner: claude\ndate: 2026-10-01\n---\n\n### Goal\n\nA brief.\n",
    );
    write(&change.join("plan-prompt.md"), "prompt\n");
    write(
        &repo.root.join("openspec/specs/zeta/spec.md"),
        concat!(
            "# zeta\n\n## Purpose\n\nZeta.\n\n## Requirements\n\n",
            "### Requirement: Kept\nIt SHALL keep.\n\n",
            "#### Scenario: Keeps\n- **WHEN** a\n- **THEN** b\n\n",
            "### Requirement: Gone\nIt SHALL go.\n\n",
            "#### Scenario: Goes\n- **WHEN** a\n- **THEN** b\n\n",
            "### Requirement: Old name\nIt SHALL move.\n\n",
            "#### Scenario: Moves\n- **WHEN** a\n- **THEN** b\n",
        ),
    );
    write(
        &change.join("specs/zeta/spec.md"),
        concat!(
            "## ADDED Requirements\n\n",
            "### Requirement: New\nIt SHALL be new.\n\n",
            "#### Scenario: Is new\n- **WHEN** a\n- **THEN** b\n\n",
            "## MODIFIED Requirements\n\n",
            "### Requirement: Kept\nIt SHALL keep more.\n\n",
            "#### Scenario: Keeps\n- **WHEN** a\n- **THEN** c\n\n",
            "### Requirement: Missing\nIt SHALL be missing.\n\n",
            "#### Scenario: Misses\n- **WHEN** a\n- **THEN** b\n\n",
            "## REMOVED Requirements\n\n",
            "### Requirement: Gone\n**Reason**: gone\n**Migration**: none\n\n",
            "## RENAMED Requirements\n\n",
            "- FROM: `### Requirement: Old name`\n",
            "- TO: `### Requirement: New name`\n",
        ),
    );
}

/// Writes `planned-007`'s finished planner run with the change folder's seal.
fn planned(repo: &Repo) {
    let change = repo.root.join("openspec/changes/007-unplanned");
    let hash = change_folder_seal(&change).expect("the change folder is sealed");
    write(
        &change.join(".run/plan-run.md"),
        &format!(
            "---\noutcome: lint_red\nchanged:\n  - tasks/1.md\nat: 2026-10-02T09:30:00.000Z\nhash: \"{}\"\n---\n- tasks/1.md: verify is the planning sentinel\n",
            hash.as_str()
        ),
    );
}

/// Writes `planning-007`'s live planner run for this test process.
fn planning(repo: &Repo) {
    let change = repo.root.join("openspec/changes/007-unplanned");
    write(
        &change.join(".run/plan-run.md"),
        &format!(
            "---\noutcome: running\nchanged: []\nat: 2026-10-02T09:30:00.000Z\npid: {}\n---\n",
            std::process::id()
        ),
    );
}

/// Adds the measured task events and a usage pause to `002-approved`.
fn measured(repo: &Repo) {
    let run = repo.root.join(APPROVED).join(".run");
    append(
        &run.join("events/1.jsonl"),
        concat!(
            "{\"type\":\"started\",\"timestamp\":\"2026-10-02T09:10:00.000Z\",\"data\":{\"attempt\":2}}\n",
            "{\"type\":\"measures\",\"timestamp\":\"2026-10-02T09:10:00.000Z\",\"data\":{\"phase\":\"start\",\"scopeFiles\":1}}\n",
            "{\"type\":\"tokens\",\"timestamp\":\"2026-10-02T09:11:00.000Z\",\"data\":{\"promptTokens\":10,\"candidateTokens\":1,\"totalTokens\":11,\"cost\":0.25}}\n",
            "{\"type\":\"tokens\",\"timestamp\":\"2026-10-02T09:12:00.000Z\",\"data\":{\"promptTokens\":10,\"candidateTokens\":1,\"totalTokens\":11,\"cost\":0.125}}\n",
            "{\"type\":\"measures\",\"timestamp\":\"2026-10-02T09:13:01.250Z\",\"data\":{\"phase\":\"end\",\"changedFiles\":1}}\n",
        ),
    );
    write(
        &run.join("paused.md"),
        "---\ntask: \"2\"\nuntil: \"2126-01-02T03:04:05.000Z\"\nsource: harness\n---\nlimit reached\n",
    );
}

/// Rewrites the call time and running task's elapsed seconds to the golden clock.
fn normalize(mut document: Value, base: &Path) -> Value {
    let as_of = document["asOf"].as_str().expect("asOf is text");
    let as_of_ms = timestamp_ms(as_of).expect("asOf is a timestamp");
    let clock_ms = timestamp_ms(CLOCK).expect("the clock is a timestamp");
    assert!(as_of_ms > clock_ms, "asOf {as_of} is after the clock");
    document["asOf"] = json!(CLOCK);
    let tasks = document["tasks"].as_array_mut().expect("tasks is an array");
    for task in tasks {
        if let Some(start) = task["runningStart"].as_str() {
            let start_ms = timestamp_ms(start).expect("runningStart is a timestamp");
            let actual = task["runningElapsedSeconds"]
                .as_i64()
                .expect("a running task counts its seconds");
            assert_eq!(
                actual,
                elapsed_seconds(as_of_ms, start_ms),
                "running task seconds"
            );
            task["runningElapsedSeconds"] = json!(elapsed_seconds(clock_ms, start_ms));
        }
    }
    let text = serde_json::to_string(&document).expect("the document renders");
    let replaced = replace_base(&text, base);
    serde_json::from_str(&replaced).expect("the replaced document parses")
}

/// Whole seconds from a lock start to now, rounded half up, never below 0.
fn elapsed_seconds(now_ms: i64, start_ms: i64) -> i64 {
    let delta = (i128::from(now_ms) - i128::from(start_ms)).max(0);
    i64::try_from((delta + 500) / 1000).unwrap_or(i64::MAX)
}

/// Compares each top-level member so a failure names the member.
fn assert_members(actual: &Value, expected: &Value, label: &str) {
    let actual = actual.as_object().expect("the document is an object");
    let expected = expected.as_object().expect("the golden is an object");
    for (member, value) in expected {
        assert_eq!(actual.get(member), Some(value), "{label}: member {member}");
    }
    for member in actual.keys() {
        assert!(
            expected.contains_key(member),
            "{label}: unexpected member {member}"
        );
    }
}

/// Reads and parses one document golden.
fn golden(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/document-golden")
        .join(name);
    let text = fs::read_to_string(path).expect("the golden reads");
    serde_json::from_str(&text).expect("the golden parses")
}
