//! Proves the headless planner's argument refusals, run checks, outcomes and
//! notes, and the UTC form its records carry.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::event::{AutoSteerOutcome, Event, PlanRanData, PlanRunOutcome};
use osq_core::{Feature, FeatureError, Invocation, Output, parse_event_line};
use osq_feature_plan::PlanFeature;
use osq_kernel_storage::{PlanRunRecord, read_plan_run_record};

#[path = "../src/run/time.rs"]
mod source_time;

#[path = "../src/run/scratch.rs"]
#[allow(
    dead_code,
    reason = "the scratch tests drive only some helpers directly; the worker tests drive the rest"
)]
mod source_scratch;

/// The fixed clock every worker run uses: `2026-10-21T12:00:00.000Z`.
const NOW: i64 = 1_792_584_000_000;

/// The change folder every worker repository holds.
const FOLDER: &str = "001-a";

/// The path of the committed fake pi.
fn fake_pi() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-run/fake-pi.sh")
}

/// A scratch folder for one test, removing any left-over folder.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_run_worker")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// One scratch repository and the paths its osq.toml names.
struct Fixture {
    /// The scratch folder that holds the repository.
    scratch: PathBuf,
    /// The repository's top level.
    root: PathBuf,
    /// The worktree root the config names.
    worktrees: PathBuf,
    /// The checkout's change folder.
    folder: PathBuf,
}

impl Fixture {
    /// Writes the root's `osq.toml`.
    fn config(&self, text: &str) {
        fs::write(self.root.join("osq.toml"), text).expect("osq.toml is written");
    }

    /// The standard config: pi plans, vcs is on, and prepare passes.
    fn standard_config(&self) -> String {
        self.config_text(
            "[planner]\nharness = \"pi\"\nmodel = \"m\"\n",
            "prepare = \"true\"\n",
        )
    }

    /// A config with the row's planner table and extra vcs keys.
    fn config_text(&self, planner: &str, vcs_extra: &str) -> String {
        format!(
            "[executor]\nharness = \"pi\"\n\n{planner}\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\nworktreeRoot = \"{}\"\n{vcs_extra}\n[pi]\nbin = \"{}\"\n\n[timeouts]\nharnessKillGracePeriodMs = 300\n",
            self.worktrees.display(),
            fake_pi().display()
        )
    }
}

/// The `plan` arguments for a worker run.
fn worker_args() -> Vec<String> {
    vec![
        FOLDER.to_owned(),
        String::from("--run"),
        String::from("--worker"),
    ]
}

/// Builds a committed scratch repository holding change `001-a` and `mode`.
fn build(name: &str, mode: &str) -> Fixture {
    let scratch = scratch(name);
    let root = scratch.join("repo");
    let worktrees = scratch.join("worktrees");
    let folder = root.join("openspec/changes").join(FOLDER);
    fs::create_dir_all(folder.join("tasks")).expect("the change folder is created");
    fs::create_dir_all(root.join(".plan-run")).expect("the mode folder is created");
    fs::write(
        folder.join("proposal.md"),
        "---\ntitle: A\nverify: \"true\"\n---\n## Goal\n\nA.\n",
    )
    .expect("the proposal is written");
    fs::write(
        folder.join("tasks/1.md"),
        "---\ntitle: T\nverify: \"true\"\nscope:\n  - a.txt\n---\n- [ ] a\n",
    )
    .expect("the task is written");
    fs::write(folder.join("plan-prompt.md"), "# Prompt\n\nDo it.\n")
        .expect("the prompt is written");
    fs::write(root.join(".plan-run-mode"), mode).expect("the mode is written");
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.name", "Osq Tester"]);
    git(&root, &["config", "user.email", "tester@example.com"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    let fixture = Fixture {
        scratch,
        root,
        worktrees,
        folder,
    };
    fixture.config(&fixture.standard_config());
    fixture
}

/// Runs `git` with isolated settings, giving its standard output.
fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", root)
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "maintenance.auto")
        .env("GIT_CONFIG_VALUE_0", "false")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed in {}: {}",
        args.join(" "),
        root.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Runs `plan` at the fixed clock with `args` on `root`.
fn run(root: &Path, args: &[&str]) -> Result<Output, FeatureError> {
    PlanFeature::at(NOW).run(&Invocation::new(
        root,
        "plan",
        args.iter().map(|arg| (*arg).to_owned()).collect(),
    ))
}

/// The change folder's `.run/plan-run.md`, when it reads.
fn record(fixture: &Fixture) -> Option<PlanRunRecord> {
    read_plan_run_record(&fixture.folder)
}

/// The last `plan_ran` event of the change folder's change stream.
fn plan_ran(fixture: &Fixture) -> PlanRanData {
    let path = fixture.folder.join(".run/events/change.jsonl");
    let text = fs::read_to_string(&path).expect("the change stream reads");
    let line = text.lines().last().expect("the change stream holds a line");
    let envelope = parse_event_line(line).expect("the event line parses");
    match envelope.event {
        Event::PlanRan(data) => data,
        other => panic!("expected plan_ran, got {other:?}"),
    }
}

/// Proves "Plan event lines" for the worker's own event data.
///
/// Covers: rust-plan/worker-outcomes
#[test]
fn planned_event_fields() {
    let fixture = build(
        "planned_event_fields",
        "printf '\\nmore\\n' >> openspec/changes/001-a/proposal.md\n",
    );
    let output = run(&fixture.root, &["001", "--run", "--worker"]).expect("the worker runs");
    assert_eq!(output.text, "Planner for 001-a: planned\n");
    let data = plan_ran(&fixture);
    assert_eq!(data.outcome, PlanRunOutcome::Planned);
    assert_eq!(data.harness, "pi");
    assert_eq!(data.model.0.as_deref(), Some("m"));
    assert!(data.duration.as_u64().is_some_and(|seconds| seconds <= 5));
    assert_eq!(data.exit_code.0, Some(0));
    assert_eq!(data.changed, vec!["proposal.md"]);
    assert_eq!(data.output, None);
}

/// Proves every row of "Run argument refusals".
///
/// Covers: rust-plan/run-argument-refusals
#[test]
fn run_argument_refusals() {
    let root = scratch("run_argument_refusals");
    let rows: [(&[&str], &str); 7] = [
        (
            &["x", "--run", "--print"],
            "`--run` cannot be combined with `--print`",
        ),
        (
            &["x", "--run", "--brief", "b.md"],
            "`--run` cannot be combined with `--brief`",
        ),
        (
            &["--next", "--run"],
            "`--run` cannot be combined with `--next`",
        ),
        (&["x", "--worker"], "`--worker` is valid only with `--run`"),
        (
            &["x", "--notes", "hi", "--worker"],
            "`--notes` is valid only with `--run`",
        ),
        (&["--run"], "Provide a change name or use `plan --next`"),
        (
            &["x", "--run", "--run"],
            "expected --next [<slug>] [--replan] [--print], <id> [--print] or <name> --brief <file> [--print]",
        ),
    ];
    for (args, message) in rows {
        let error = run(&root, args).expect_err("the run is refused");
        assert_eq!(error, FeatureError::usage("plan", message), "args {args:?}");
    }
}

/// One row of "Plan run refusals": planner table, whether vcs is enabled,
/// whether the change folder exists, and the message.
type RefusalRow = (&'static str, bool, bool, &'static str);

/// The rows of "Plan run refusals".
const REFUSAL_ROWS: [RefusalRow; 6] = [
    (
        "[planner]\nharness = \"pi\"\nmodel = \"m\"\n",
        false,
        true,
        "`osq plan --run` needs vcs.enabled",
    ),
    (
        "",
        true,
        true,
        "`osq plan --run` needs a [planner] table with harness and model in osq.toml",
    ),
    (
        "[planner]\nharness = \"codex\"\nmodel = \"m\"\n",
        true,
        true,
        "`osq plan --run` runs the pi, opencode and claude harnesses only; [planner] names codex",
    ),
    (
        "[planner]\nharness = \"pi\"\nmodel = \"m\"\n",
        true,
        false,
        "No change matching \"001\" in the checkout for osq plan --run",
    ),
    (
        "[planner]\nharness = \"pi\"\nmodel = \"m\"\n",
        true,
        true,
        "001-a is approved; osq plan --run plans an unapproved change only",
    ),
    (
        "[planner]\nharness = \"pi\"\nmodel = \"m\"\n",
        true,
        true,
        "001-a has no plan-prompt.md; run osq plan --next or osq plan <name> --brief first",
    ),
];

/// Proves every row of "Plan run refusals", for both run forms.
///
/// Covers: rust-plan/plan-run-refusals
#[test]
fn plan_run_refusals() {
    for (index, row) in REFUSAL_ROWS.into_iter().enumerate() {
        for worker in [false, true] {
            assert_refusal_row(index, row, worker);
        }
    }
}

/// Checks one "Plan run refusals" row for one run form.
fn assert_refusal_row(index: usize, row: RefusalRow, worker: bool) {
    let (planner, vcs_enabled, change, message) = row;
    let fixture = build(
        &format!("plan_run_refusals/{index}/{worker}"),
        "printf marker > marker.txt\n",
    );
    let vcs = if vcs_enabled {
        format!(
            "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\nworktreeRoot = \"{}\"\n",
            fixture.worktrees.display()
        )
    } else {
        String::new()
    };
    fixture.config(&format!(
        "[executor]\nharness = \"pi\"\n\n{planner}\n{vcs}\n[pi]\nbin = \"{}\"\n",
        fake_pi().display()
    ));
    prepare_refusal_change(index, change, &fixture);
    let mut args = vec!["001".to_owned(), String::from("--run")];
    if worker {
        args.push(String::from("--worker"));
    }
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let error = run(&fixture.root, &refs).expect_err("the run is refused");
    assert_eq!(
        error,
        FeatureError::failed("plan", message),
        "row {index}, worker {worker}"
    );
    assert!(
        record(&fixture).is_none(),
        "row {index} writes no plan-run record"
    );
    assert!(
        !fixture.root.join("marker.txt").exists(),
        "row {index} starts no planner"
    );
    assert!(
        !fixture.root.join(".planning").exists(),
        "row {index} makes no scratch tree"
    );
}

/// Puts one "Plan run refusals" row's change folder in place.
fn prepare_refusal_change(index: usize, change: bool, fixture: &Fixture) {
    if change {
        if index == 4 {
            fs::create_dir_all(fixture.folder.join(".run")).expect("the run folder is made");
            fs::write(fixture.folder.join(".run/approved"), "sealed\n")
                .expect("the approval is written");
        }
        if index == 5 {
            fs::remove_file(fixture.folder.join("plan-prompt.md")).expect("the prompt is removed");
        }
        return;
    }
    fs::remove_dir_all(fixture.root.join("openspec/changes"))
        .expect("the change folder is removed");
}

/// One row of "Worker outcomes": name, mode, output, changed, record outcome,
/// whether the record is left running, and its exit code.
type WorkerRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    AutoSteerOutcome,
    bool,
    Option<i64>,
);

/// The rows of "Worker outcomes".
const WORKER_ROWS: [WorkerRow; 4] = [
    (
        "writes",
        "mkdir -p openspec/changes/001-a/tasks\nprintf -- '---\\ntitle: Two\\nverify: \"true\"\\n---\\n- [ ] x\\n' > openspec/changes/001-a/tasks/2.md\nprintf '\\nmore\\n' >> openspec/changes/001-a/proposal.md\n",
        "Planner for 001-a: planned\n",
        &["proposal.md", "tasks/2.md"],
        AutoSteerOutcome::Running,
        true,
        Some(0),
    ),
    (
        "unchanged",
        "",
        "Planner for 001-a: unchanged\n",
        &[],
        AutoSteerOutcome::Unchanged,
        false,
        Some(0),
    ),
    (
        "failed",
        "printf '\\nmore\\n' >> openspec/changes/001-a/proposal.md\nexit 1\n",
        "Planner for 001-a: failed\n",
        &["proposal.md"],
        AutoSteerOutcome::Failed,
        false,
        Some(1),
    ),
    (
        "removed",
        "rm -f openspec/changes/001-a/tasks/1.md\n",
        "Planner for 001-a: planned\n",
        &["tasks/1.md"],
        AutoSteerOutcome::Running,
        true,
        Some(0),
    ),
];

/// Proves every row of "Worker outcomes".
///
/// Covers: rust-plan/worker-outcomes
#[test]
fn worker_outcomes() {
    for row in WORKER_ROWS {
        assert_worker_row(row);
    }
}

/// Checks one "Worker outcomes" row.
fn assert_worker_row(row: WorkerRow) {
    let (name, mode, text, changed, auto, running, exit_code) = row;
    let fixture = build(&format!("worker_outcomes/{name}"), mode);
    let proposal_before =
        fs::read(fixture.folder.join("proposal.md")).expect("the proposal reads before the run");
    let output = run(&fixture.root, &["001", "--run", "--worker"]).expect("the worker runs");
    assert_eq!(output.text, text, "row {name} output");
    let expected: Vec<String> = changed.iter().map(|path| (*path).to_owned()).collect();
    let data = plan_ran(&fixture);
    assert_eq!(data.changed, expected, "row {name} changed");
    assert_eq!(data.exit_code.0, exit_code, "row {name} exit code");
    let value = record(&fixture).expect("the record reads");
    assert_eq!(value.outcome, auto, "row {name} record outcome");
    if running {
        assert_eq!(value.pid, Some(std::process::id()), "row {name} pid");
        assert_eq!(value.hash, None, "row {name} hash");
        assert!(value.changed.is_empty(), "row {name} record changed");
    } else {
        assert_eq!(value.changed, expected, "row {name} record changed");
        assert_eq!(value.pid, None, "row {name} pid");
        assert!(value.hash.is_some(), "row {name} hash");
    }
    if name == "writes" {
        assert!(fixture.folder.join("tasks/2.md").is_file());
        let proposal_after =
            fs::read(fixture.folder.join("proposal.md")).expect("the proposal reads after the run");
        assert_ne!(proposal_before, proposal_after, "the proposal changed");
    }
    if name == "removed" {
        assert!(!fixture.folder.join("tasks/1.md").exists());
    }
    assert_scratch_gone(&fixture);
}

/// Proves each harness osq can start plans under its own name.
///
/// Covers: rust-plan/a-planner-on-another-harness
#[test]
fn a_planner_on_another_harness() {
    for harness in ["opencode", "claude"] {
        let fixture = build(
            &format!("a_planner_on_another_harness/{harness}"),
            "printf '%s\\n' \"$@\" > openspec/changes/001-a/asked.txt\n",
        );
        let planner = format!(
            "[planner]\nharness = \"{harness}\"\nmodel = \"m\"\n\n[{harness}]\nbin = \"{}\"\n",
            fake_pi().display()
        );
        fixture.config(&fixture.config_text(&planner, ""));
        let output = run(&fixture.root, &["001", "--run", "--worker"]).expect("the worker runs");
        assert_eq!(output.text, "Planner for 001-a: planned\n", "{harness}");
        let data = plan_ran(&fixture);
        assert_eq!(data.harness, harness);
        assert_eq!(data.model.0.as_deref(), Some("m"), "{harness}");
        assert_eq!(data.changed, ["asked.txt"], "{harness}");
        let asked = fs::read_to_string(fixture.folder.join("asked.txt")).expect("the arguments");
        assert_eq!(
            asked.contains("--agent\nosq-planner\n"),
            harness == "opencode",
            "{asked}"
        );
        assert_scratch_gone(&fixture);
    }
}

/// The line a prompt with notes ends with.
const CLOSING: &str = "When you are done, end with a short message to the person in plain words: what you changed, or the one question you need answered.";

/// Proves "Notes reach the planner".
///
/// Covers: rust-plan/notes-reach-the-planner
#[test]
fn notes_reach_the_planner() {
    let prompt_file = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_run_worker")
        .join("notes_prompt.txt");
    let _ = fs::remove_file(&prompt_file);
    let mode = format!("printf '%s' \"$last\" > '{}'\n", prompt_file.display());
    let fixture = build("notes_reach_the_planner", &mode);
    let args = worker_args();
    let mut refs: Vec<&str> = args.iter().map(String::as_str).collect();
    refs.push("--notes");
    refs.push("keep it small");
    run(&fixture.root, &refs).expect("the worker runs");
    let prompt = fs::read_to_string(&prompt_file).expect("the prompt is written");
    let expected = format!(
        "{}\n\n## Notes from the human\n\nkeep it small\n\n{CLOSING}",
        fs::read_to_string(fixture.folder.join("plan-prompt.md")).expect("the prompt reads")
    );
    assert_eq!(prompt, expected);
}

/// Proves a failing prepare makes the run failed with its output.
///
/// Covers: rust-plan/worker-outcomes
#[test]
fn prepare_failure_is_recorded() {
    let fixture = build("prepare_failure_is_recorded", "");
    fixture.config(&fixture.config_text(
        "[planner]\nharness = \"pi\"\nmodel = \"m\"\n",
        "prepare = \"echo prepare said no; exit 3\"\n",
    ));
    let output = run(&fixture.root, &["001", "--run", "--worker"]).expect("the worker runs");
    assert_eq!(output.text, "Planner for 001-a: failed\n");
    let data = plan_ran(&fixture);
    assert_eq!(data.outcome, PlanRunOutcome::Failed);
    assert_eq!(data.exit_code.0, None);
    assert!(
        data.output
            .as_deref()
            .is_some_and(|output| output.contains("prepare said no")),
        "the prepare output is recorded"
    );
    let value = record(&fixture).expect("the record reads");
    assert_eq!(value.outcome, AutoSteerOutcome::Failed);
}

/// Proves a planner that cannot start makes the run failed.
///
/// Covers: rust-plan/worker-outcomes
#[test]
fn planner_that_cannot_start_is_failed() {
    let fixture = build("planner_that_cannot_start_is_failed", "");
    fixture.config(&format!(
        "[executor]\nharness = \"pi\"\n\n[planner]\nharness = \"pi\"\nmodel = \"m\"\n\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\nworktreeRoot = \"{}\"\n\n[pi]\nbin = \"{}\"\n",
        fixture.worktrees.display(),
        fixture.scratch.join("missing-pi").display()
    ));
    let output = run(&fixture.root, &["001", "--run", "--worker"]).expect("the worker runs");
    assert_eq!(output.text, "Planner for 001-a: failed\n");
    let data = plan_ran(&fixture);
    assert_eq!(data.outcome, PlanRunOutcome::Failed);
    assert_eq!(data.exit_code.0, None);
    assert!(
        data.output
            .as_deref()
            .is_some_and(|output| output.starts_with("cannot start ")),
        "the start error is recorded"
    );
    assert_scratch_gone(&fixture);
}

/// Proves a planner that hits its timeout is recorded as timed out.
///
/// Covers: rust-plan/worker-outcomes
#[test]
fn timeout_is_recorded() {
    let fixture = build("timeout_is_recorded", "sleep 3\n");
    fixture.config(&format!(
        "[executor]\nharness = \"pi\"\n\n[planner]\nharness = \"pi\"\nmodel = \"m\"\n\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\nworktreeRoot = \"{}\"\n\n[pi]\nbin = \"{}\"\n\n[timeouts]\ntaskTimeoutSeconds = 1\nharnessKillGracePeriodMs = 300\n",
        fixture.worktrees.display(),
        fake_pi().display()
    ));
    let output = run(&fixture.root, &["001", "--run", "--worker"]).expect("the worker runs");
    assert_eq!(output.text, "Planner for 001-a: timed_out\n");
    let data = plan_ran(&fixture);
    assert_eq!(data.outcome, PlanRunOutcome::TimedOut);
    assert_eq!(data.exit_code.0, Some(124));
    assert_scratch_gone(&fixture);
}

/// Proves the planner's own pi events reach its stream.
///
/// Covers: rust-plan/worker-outcomes
#[test]
fn planner_events_are_appended() {
    let fixture = build(
        "planner_events_are_appended",
        "printf '%s\\n' '{\"type\":\"message_end\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"hi\"}]}}'\n",
    );
    run(&fixture.root, &["001", "--run", "--worker"]).expect("the worker runs");
    let text = fs::read_to_string(fixture.folder.join(".run/events/planner.jsonl"))
        .expect("the planner stream reads");
    let events: Vec<Event> = text
        .lines()
        .map(|line| {
            parse_event_line(line)
                .expect("the planner line parses")
                .event
        })
        .collect();
    let [Event::PlanAsked(asked), Event::Text(said)] = events.as_slice() else {
        panic!("expected plan_asked and text, got {events:?}");
    };
    assert_eq!(asked.notes.0, None);
    assert_eq!(said.text, "hi");
}

/// Proves the scratch tree and its worktree record are gone after the run.
fn assert_scratch_gone(fixture: &Fixture) {
    let scratch = fixture
        .worktrees
        .join("repo")
        .join(".planning")
        .join(FOLDER);
    assert!(!scratch.exists(), "the scratch tree is removed");
    let worktrees = git(&fixture.root, &["worktree", "list", "--porcelain"]);
    assert!(
        !worktrees.contains(".planning"),
        "git records no scratch worktree: {worktrees}"
    );
}

/// Proves the scratch helpers that the worker rows cannot reach directly.
///
/// Covers: rust-plan/worker-outcomes
#[test]
fn scratch_files_and_folders() {
    let root = scratch("scratch_files_and_folders");
    let source = root.join("source");
    fs::create_dir_all(source.join("sub")).expect("the source folders are made");
    fs::write(source.join("a.txt"), "a\n").expect("the file is written");
    fs::write(source.join("sub/b.txt"), "b\n").expect("the file is written");
    fs::create_dir_all(source.join(".run")).expect("the run folder is made");
    fs::write(source.join(".run/approved"), "x\n").expect("the run file is written");
    let files = source_scratch::read_files(&source).expect("the files read");
    let names: Vec<&String> = files.keys().collect();
    assert_eq!(names, vec!["a.txt", "sub/b.txt"]);
    let target = root.join("target");
    fs::create_dir_all(&target).expect("the target is made");
    fs::write(target.join("old.txt"), "old\n").expect("the old file is written");
    source_scratch::replace_change(&source, &target).expect("the change is replaced");
    assert!(!target.join("old.txt").exists(), "the old file is removed");
    assert!(
        !target.join(".run").exists(),
        "the run folder is not copied"
    );
    assert_eq!(
        fs::read_to_string(target.join("a.txt")).expect("the copied file reads"),
        "a\n"
    );
    let missing = root.join("missing");
    assert!(
        source_scratch::read_files(&missing)
            .expect("a missing folder reads empty")
            .is_empty()
    );
    assert!(
        source_scratch::read_files(&target.join("a.txt")).is_err(),
        "a file is not a folder"
    );
    source_scratch::remove_folder(&missing).expect("a missing folder is removed");
    assert!(
        source_scratch::remove_folder(&target.join("a.txt")).is_err(),
        "a file is not removed as a folder"
    );
}

/// Proves the scratch path is `.planning/<folder>` under the stacked parent.
///
/// Covers: rust-plan/worker-outcomes
#[test]
fn scratch_path() {
    let fixture = build("scratch_path", "");
    let config = osq_kernel_config::load_config(&fixture.root).expect("the config loads");
    let expected = fixture
        .worktrees
        .join("repo")
        .join(".planning")
        .join(FOLDER);
    assert_eq!(
        source_scratch::path(&config, &fixture.root, FOLDER),
        expected
    );
}

/// Proves the fixed UTC form across era, leap-year and month edges.
///
/// Covers: rust-plan/worker-outcomes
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
        assert_eq!(source_time::format_utc(ms), expected, "{ms}");
    }
    let before = real_now_ms();
    let now = source_time::now_ms();
    let after = real_now_ms();
    assert!(before <= now && now <= after, "the clock is UTC now");
}

/// The system clock as epoch milliseconds, for the clock's bounds.
fn real_now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after the epoch");
    i64::try_from(elapsed.as_millis()).expect("the time fits in i64")
}
