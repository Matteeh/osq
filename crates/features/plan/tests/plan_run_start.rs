//! Proves the detached planner start and its one-planner-at-a-time refusal.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use osq_core::event::AutoSteerOutcome;
use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_feature_plan::PlanFeature;
use osq_kernel_storage::{PlanRunRecord, read_plan_run_record, write_plan_run};

/// The fixed clock the start records: `2026-10-21T12:00:00.000Z`.
const NOW: i64 = 1_792_584_000_000;

/// The change folder every start repository holds.
const FOLDER: &str = "001-a";

/// The file the committed fake worker writes its arguments to.
const ARGS: &str = ".plan-run-start-args";

/// The longest a start's argument file waits to appear.
const WAIT: Duration = Duration::from_secs(3);

/// The path of the committed fake plan worker.
fn fake_worker() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-run-start/record-args.sh")
}

/// A scratch folder for one test, removing any left-over folder.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_run_start")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// One scratch repository and the paths its start needs.
struct Fixture {
    /// The repository's top level, which is also the start's root.
    root: PathBuf,
    /// The checkout's change folder.
    folder: PathBuf,
}

impl Fixture {
    /// The change folder's `.run/plan-run.md`.
    fn run_md(&self) -> PathBuf {
        self.folder.join(".run").join("plan-run.md")
    }

    /// The file the fake worker writes its arguments to.
    fn args(&self) -> PathBuf {
        self.root.join(ARGS)
    }
}

/// Builds a committed scratch repository holding unapproved change `001-a`.
fn build(name: &str) -> Fixture {
    let scratch = scratch(name);
    let root = scratch.join("repo");
    let folder = root.join("openspec/changes").join(FOLDER);
    fs::create_dir_all(folder.join("tasks")).expect("the change folder is created");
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
    fs::write(
        root.join("osq.toml"),
        "[planner]\nharness = \"pi\"\nmodel = \"m\"\n\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n",
    )
    .expect("osq.toml is written");
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.name", "Osq Tester"]);
    git(&root, &["config", "user.email", "tester@example.com"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    Fixture { root, folder }
}

/// Runs `git` with isolated settings in `root`.
fn git(root: &Path, args: &[&str]) {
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
}

/// Runs `plan` at the fixed clock with `args` on `root`, using `program`.
fn run(root: &Path, program: &Path, args: &[&str]) -> Result<Output, FeatureError> {
    PlanFeature::at(NOW)
        .with_program(program)
        .run(&Invocation::new(
            root,
            "plan",
            args.iter().map(|arg| (*arg).to_owned()).collect(),
        ))
}

/// Waits for the fake worker's argument file and reads its lines.
fn wait_for_args(fixture: &Fixture) -> Vec<String> {
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        if let Ok(text) = fs::read_to_string(fixture.args()) {
            return text.lines().map(str::to_owned).collect();
        }
        sleep(Duration::from_millis(10));
    }
    panic!("the started planner writes its arguments before the limit");
}

/// Reads the pid out of the start's output line.
fn started_pid(text: &str) -> u32 {
    let prefix = "Planner started for 001-a (pid ";
    let suffix = "). Its outcome goes to openspec/changes/001-a/.run/plan-run.md.\n";
    let pid = text
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_suffix(suffix))
        .unwrap_or_else(|| panic!("the start line reads as specified: {text:?}"));
    pid.parse().expect("the started pid is a number")
}

/// Proves "Start a planner", without and with notes.
///
/// Covers: rust-plan/start-a-planner
#[test]
fn start_a_planner() {
    for (name, notes) in [("plain", None), ("noted", Some("keep it small"))] {
        let fixture = build(name);
        let mut args = vec!["001", "--run"];
        if let Some(notes) = notes {
            args.extend(["--notes", notes]);
        }
        let output = run(&fixture.root, &fake_worker(), &args).expect("the planner starts");
        let pid = started_pid(&output.text);
        assert!(pid > 0, "the started pid is real");

        let record = read_plan_run_record(&fixture.folder).expect("the record reads");
        assert_eq!(record.outcome, AutoSteerOutcome::Running, "case {name}");
        assert_eq!(record.pid, Some(pid), "case {name}");
        assert_eq!(record.at, "2026-10-21T12:00:00.000Z", "case {name}");
        assert!(record.changed.is_empty(), "case {name}");
        assert_eq!(record.hash, None, "case {name}");

        let mut expected = vec!["plan", "001-a", "--run", "--worker"];
        if let Some(notes) = notes {
            expected.extend(["--notes", notes]);
        }
        assert_eq!(wait_for_args(&fixture), expected, "case {name}");
        assert!(
            fixture.folder.join(".run/logs/plan-run.log").is_file(),
            "case {name} writes the log"
        );
    }
}

/// Proves "One planner at a time".
///
/// Covers: rust-plan/one-planner-at-a-time
#[test]
fn one_planner_at_a_time() {
    let fixture = build("one_planner_at_a_time");
    let running = PlanRunRecord {
        outcome: AutoSteerOutcome::Running,
        changed: Vec::new(),
        at: String::from("2026-11-21T10:05:00.000Z"),
        pid: Some(std::process::id()),
        hash: None,
        detail: None,
    };
    write_plan_run(&fixture.folder, &running).expect("the running record is written");
    let before = fs::read(fixture.run_md()).expect("the record reads before the run");

    let error = run(&fixture.root, &fake_worker(), &["001", "--run"])
        .expect_err("a live planner refuses the start");
    assert_eq!(
        error,
        FeatureError::failed(
            "plan",
            "a planner is already running for 001-a since 2026-11-21 10:05 UTC"
        )
    );
    assert!(!fixture.args().exists(), "no program starts");
    assert_eq!(
        fs::read(fixture.run_md()).expect("the record reads after the run"),
        before,
        "the record is unchanged"
    );
}
