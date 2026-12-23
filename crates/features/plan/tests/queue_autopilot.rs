//! Proves the `queue --autopilot` planner step's scenarios.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use osq_core::event::AutoSteerOutcome;
use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_feature_plan::PlanFeature;
use osq_kernel_storage::{
    AutopilotMarker, PlanRunRecord, change_folder_seal, read_autopilot_marker,
    read_plan_run_record, read_queue_approval, write_autopilot_marker, write_plan_run,
};

/// The fixed clock every step records: `2026-11-29T10:00:00.000Z`.
const NOW: i64 = 1_795_946_400_000;

/// The date-time that clock writes.
const NOW_ISO: &str = "2026-11-29T10:00:00.000Z";

/// The four-item queue every autopilot step starts from.
const QUEUE: &str = "## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n\n## [d] D\n\nDepends on: nothing\n\nD.\n";

/// The queue with `d`'s body changed after approval.
const QUEUE_CHANGED_D: &str = "## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n\n## [d] D\n\nDepends on: nothing\n\nD changed.\n";

/// The file the fake plan worker appends its arguments to.
const ARGS: &str = ".queue-autopilot-args";

/// The longest a start's argument file waits to appear.
const WAIT: Duration = Duration::from_secs(3);

/// The path of the committed fake plan worker.
fn fake_worker() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/queue-autopilot/record-args.sh")
}

/// Creates an empty scratch root for one case, removing any left-over folder.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("queue_autopilot")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Writes one file under `root`, creating its parent folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the file's folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Runs `git` in `dir` with only the scratch repository's own settings.
fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", dir)
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "maintenance.auto")
        .env("GIT_CONFIG_VALUE_0", "false")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed in {}: {}",
        args.join(" "),
        dir.display(),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Starts a scratch git repository at `root` with its own git identity.
fn init_repo(root: &Path) {
    fs::create_dir_all(root).expect("the repository folder is created");
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.name", "Osq Tester"]);
    git(root, &["config", "user.email", "tester@example.com"]);
}

/// Runs `queue` with `args` at `NOW` using `program`.
fn run_step(root: &Path, args: &[&str], program: &Path) -> Result<Output, FeatureError> {
    PlanFeature::at(NOW)
        .with_program(program)
        .run(&Invocation::new(
            root,
            "queue",
            args.iter().map(|arg| (*arg).to_owned()).collect(),
        ))
}

/// Runs `queue approve` at `NOW` and ignores its text.
fn approve_queue(root: &Path) {
    PlanFeature::at(NOW)
        .run(&Invocation::new(
            root,
            "queue",
            vec![String::from("approve")],
        ))
        .expect("the queue is approved");
}

/// The `osq.toml` that turns autopilot on with `max_planners` and git on.
fn on_toml(max_planners: u32, worktrees: &Path) -> String {
    format!(
        "[autopilot]\nenabled = true\nmaxPlanners = {max_planners}\n\n[planner]\nharness = \"pi\"\nmodel = \"m\"\n\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\nworktreeRoot = \"{}\"\n",
        worktrees.display()
    )
}

/// The `osq.toml` that turns autopilot and git on with a pi planner.
const ON_TOML: &str = "[autopilot]\nenabled = true\n\n[planner]\nharness = \"pi\"\nmodel = \"m\"\n\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n";

/// The `osq.toml` that turns autopilot and git on with no `[planner]` table.
const NO_PLANNER: &str =
    "[autopilot]\nenabled = true\n\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n";

/// A scratch repository with an approved, later-changed queue.
struct Repo {
    /// The repository root, which is also the step's root.
    root: PathBuf,
    /// A scratch folder for worktrees.
    worktrees: PathBuf,
}

/// Builds the repository of "Autopilot plans approved items".
fn approved_repo(name: &str, max_planners: u32) -> Repo {
    let base = scratch(name);
    let root = base.join("repo");
    let worktrees = base.join("worktrees");
    fs::create_dir_all(&worktrees).expect("the worktrees folder is created");
    init_repo(&root);
    write(&root, "osq.toml", &on_toml(max_planners, &worktrees));
    write(&root, "openspec/queue.md", QUEUE);
    approve_queue(&root);
    write(&root, "openspec/queue.md", QUEUE_CHANGED_D);
    Repo { root, worktrees }
}

/// Every file under `root` except `.git`, by relative path.
fn tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    collect(root, root, &mut files);
    files
}

/// Adds one folder's files to `files`.
fn collect(root: &Path, folder: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .expect("the entry is under the root")
            .to_string_lossy()
            .replace('\\', "/");
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            if entry.file_name() != ".git" {
                collect(root, &path, files);
            }
        } else if let Ok(bytes) = fs::read(&path) {
            files.insert(relative, bytes);
        }
    }
}

/// The direct children of `root/openspec/changes`, sorted.
fn change_folders(root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join("openspec").join("changes")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Waits for the fake worker's argument file to hold at least `lines` lines.
fn wait_for_args(root: &Path, lines: usize) -> Vec<String> {
    let path = root.join(ARGS);
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        if let Ok(text) = fs::read_to_string(&path) {
            let found: Vec<String> = text.lines().map(str::to_owned).collect();
            if found.len() >= lines {
                return found;
            }
        }
        sleep(Duration::from_millis(10));
    }
    panic!("the fake worker writes {lines} argument lines before the limit");
}

/// The chunks of `lines`, four arguments each, sorted.
fn calls(lines: &[String]) -> Vec<Vec<String>> {
    let mut calls: Vec<Vec<String>> = lines
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| chunk.to_vec())
        .collect();
    calls.sort();
    calls
}

/// The expected argument chunk of starting `folder`'s planner.
fn call(folder: &str) -> Vec<String> {
    ["plan", folder, "--run", "--worker"]
        .iter()
        .map(|part| (*part).to_owned())
        .collect()
}

/// Proves every row of "Autopilot steps that start nothing".
///
/// Covers: rust-plan/autopilot-steps-that-start-nothing
#[test]
fn autopilot_steps_that_start_nothing() {
    let stop = "---\nreason: not_approved\nitem: a\ncommand: osq queue approve\nat: 2026-11-29T10:00:00.000Z\n---\n";
    let off_line = "Autopilot is off; set enabled under [autopilot] in osq.toml to run the queue\n";
    let blocked = "Autopilot starts nothing: osq.toml names no planner; add a [planner] table with harness and model\n";
    let stopped_line = "Autopilot is stopped: not_approved \u{2014} osq queue approve\n";
    let one_item = "## [a] A\n\nDepends on: nothing\n\nA.\n";
    let rows = [
        ("off", "", Some(one_item), None, off_line),
        ("no_planner", NO_PLANNER, Some(one_item), None, blocked),
        ("stopped", ON_TOML, Some(one_item), Some(stop), stopped_line),
        ("no_queue", ON_TOML, None, None, ""),
        ("unapproved", ON_TOML, Some(one_item), None, ""),
    ];
    for (name, toml, queue, stop_file, expected) in rows {
        nothing_row(name, toml, queue, stop_file, expected);
    }
}

/// Runs one row of "Autopilot steps that start nothing".
fn nothing_row(
    name: &str,
    toml: &str,
    queue: Option<&str>,
    stop_file: Option<&str>,
    expected: &str,
) {
    let root = scratch(name).join("repo");
    init_repo(&root);
    if !toml.is_empty() {
        write(&root, "osq.toml", toml);
    }
    if let Some(queue) = queue {
        write(&root, "openspec/queue.md", queue);
    }
    let approved = name != "unapproved" && queue.is_some();
    if approved {
        approve_queue(&root);
    }
    if let Some(stop_file) = stop_file {
        write(&root, "openspec/.run/autopilot-stop.md", stop_file);
    }
    let before = tree(&root);
    let output = run_step(&root, &["--autopilot"], &fake_worker()).expect("the step returns");
    assert_eq!(output.text, expected, "row {name}");
    assert_eq!(tree(&root), before, "row {name} writes nothing");
    assert!(
        change_folders(&root).is_empty(),
        "row {name} makes no change"
    );
}

/// Proves every row of "Autopilot plans approved items".
///
/// Covers: rust-plan/autopilot-plans-approved-items
#[test]
fn autopilot_plans_approved_items() {
    let rows: [(u32, &[&str]); 3] = [
        (1, &["001-a"]),
        (2, &["001-a", "002-c"]),
        (3, &["001-a", "002-c"]),
    ];
    for (max_planners, expected) in rows {
        let repo = approved_repo(&format!("plans_{max_planners}"), max_planners);
        let output = run_step(&repo.root, &["--autopilot"], &fake_worker()).expect("the step runs");
        let expected_text: String = expected
            .iter()
            .map(|folder| format!("Autopilot started a planner for {folder}\n"))
            .collect::<Vec<_>>()
            .concat();
        assert_eq!(output.text, expected_text, "maxPlanners {max_planners}");
        let approval = read_queue_approval(&repo.root).expect("the queue approval reads");
        let folder_path = repo.root.join("openspec").join("changes");
        for folder in expected {
            let change = folder_path.join(folder);
            for file in [
                "proposal.md",
                "tasks.md",
                "tasks/1.md",
                "brief.md",
                "plan-prompt.md",
            ] {
                assert!(change.join(file).is_file(), "{folder} holds {file}");
            }
            let record = read_plan_run_record(&change).expect("the plan run reads");
            assert_eq!(record.outcome, AutoSteerOutcome::Running, "{folder}");
            assert!(record.pid.is_some(), "{folder} records a pid");
            let marker = read_autopilot_marker(&change).expect("the marker reads");
            let slug = (*folder).split_once('-').map_or(*folder, |(_, slug)| slug);
            assert_eq!(marker.item, slug, "{folder} marker item");
            assert_eq!(
                marker.queue_approval, approval.hash,
                "{folder} approval hash"
            );
            assert_eq!(marker.created_at, NOW_ISO, "{folder} created at");
            assert_eq!(
                marker.planner_started_at.as_deref(),
                Some(NOW_ISO),
                "{folder}"
            );
            assert_eq!(marker.approved_at, None, "{folder}");
        }
        let lines = wait_for_args(&repo.root, expected.len() * 4);
        let wanted: Vec<Vec<String>> = expected.iter().map(|folder| call(folder)).collect();
        let mut wanted = wanted;
        wanted.sort();
        assert_eq!(calls(&lines), wanted, "maxPlanners {max_planners} calls");
    }
}

/// Rewrites `001-a`'s plan-run record as `running` under the test's pid.
fn mark_running(change: &Path) {
    write_plan_run(
        change,
        &PlanRunRecord {
            outcome: AutoSteerOutcome::Running,
            changed: Vec::new(),
            at: NOW_ISO.to_owned(),
            pid: Some(std::process::id()),
            hash: None,
            detail: None,
        },
    )
    .expect("the running record is written");
}

/// Proves every row of "Live planners take slots".
///
/// Covers: rust-plan/live-planners-take-slots
#[test]
fn live_planners_take_slots() {
    for max_planners in [1_u32, 2] {
        let repo = approved_repo(&format!("live_{max_planners}"), 1);
        run_step(&repo.root, &["--autopilot"], &fake_worker()).expect("the first step runs");
        let _ = wait_for_args(&repo.root, 4);
        let change = repo.root.join("openspec/changes/001-a");
        mark_running(&change);
        write(
            &repo.root,
            "osq.toml",
            &on_toml(max_planners, &repo.worktrees),
        );
        let _ = fs::remove_file(repo.root.join(ARGS));
        let output = run_step(&repo.root, &["--autopilot"], &fake_worker()).expect("the step runs");
        if max_planners == 1 {
            assert_eq!(output.text, "", "maxPlanners 1 starts nothing");
            assert_eq!(change_folders(&repo.root), vec!["001-a"]);
            sleep(Duration::from_millis(150));
            assert!(!repo.root.join(ARGS).exists(), "no program starts");
        } else {
            assert_eq!(
                output.text, "Autopilot started a planner for 002-c\n",
                "maxPlanners 2 starts c"
            );
            assert_eq!(change_folders(&repo.root), vec!["001-a", "002-c"]);
            let lines = wait_for_args(&repo.root, 4);
            assert_eq!(calls(&lines), vec![call("002-c")], "maxPlanners 2 call");
        }
    }
}

/// Proves a live plan run on a change without autopilot's marker takes no slot.
///
/// Implements: rust-plan/autopilot-planner-starts
#[test]
fn live_planners_without_a_marker_take_no_slot() {
    let repo = approved_repo("markerless_live", 1);
    let folder = repo.root.join("openspec/changes/001-a");
    write(
        &folder,
        "proposal.md",
        "---\ntitle: A\nverify: \"true\"\n---\n## Goal\n\nA.\n",
    );
    write(
        &folder,
        "tasks/1.md",
        "---\ntitle: T\nverify: \"true\"\nscope:\n  - a.txt\n---\n- [ ] a\n",
    );
    write(&folder, "brief.md", "---\nqueue_item: a\n---\n\nA.\n");
    write(&folder, "plan-prompt.md", "# Prompt\n\nDo it.\n");
    mark_running(&folder);
    let output = run_step(&repo.root, &["--autopilot"], &fake_worker()).expect("the step runs");
    assert_eq!(output.text, "Autopilot started a planner for 002-c\n");
    assert_eq!(change_folders(&repo.root), vec!["001-a", "002-c"]);
    let lines = wait_for_args(&repo.root, 4);
    assert_eq!(calls(&lines), vec![call("002-c")]);
}

/// Writes the unapproved `001-a` change for item `a` with a marker and,
/// when asked, a failed plan run.
fn existing_change(root: &Path, started: bool, failed: bool) {
    let folder = root.join("openspec/changes/001-a");
    write(
        &folder,
        "proposal.md",
        "---\ntitle: A\nverify: \"true\"\n---\n## Goal\n\nA.\n",
    );
    write(
        &folder,
        "tasks/1.md",
        "---\ntitle: T\nverify: \"true\"\nscope:\n  - a.txt\n---\n- [ ] a\n",
    );
    write(&folder, "brief.md", "---\nqueue_item: a\n---\n\nA.\n");
    write(&folder, "plan-prompt.md", "# Prompt\n\nDo it.\n");
    let approval = read_queue_approval(root).expect("the queue approval reads");
    let marker = AutopilotMarker {
        item: String::from("a"),
        queue_approval: approval.hash,
        created_at: NOW_ISO.to_owned(),
        planner_started_at: started.then(|| NOW_ISO.to_owned()),
        approved_at: None,
    };
    write_autopilot_marker(&folder, &marker).expect("the marker is written");
    if failed {
        let seal = change_folder_seal(&folder).expect("the folder seals");
        write_plan_run(
            &folder,
            &PlanRunRecord {
                outcome: AutoSteerOutcome::Failed,
                changed: Vec::new(),
                at: NOW_ISO.to_owned(),
                pid: None,
                hash: Some(seal.as_str().to_owned()),
                detail: None,
            },
        )
        .expect("the failed record is written");
    }
}

/// Proves every row of "A change without a planner start is finished".
///
/// Covers: rust-plan/a-change-without-a-planner-start-is-finished
#[test]
fn change_without_planner_start_is_finished() {
    for (name, started, failed, expected, program_calls) in [
        (
            "unstarted",
            false,
            false,
            "Autopilot started a planner for 001-a\n",
            1_usize,
        ),
        ("failed", true, true, "", 0),
    ] {
        let repo = approved_repo(name, 1);
        existing_change(&repo.root, started, failed);
        let output = run_step(&repo.root, &["--autopilot"], &fake_worker()).expect("the step runs");
        assert_eq!(output.text, expected, "row {name}");
        assert_eq!(
            change_folders(&repo.root),
            vec!["001-a"],
            "row {name} folders"
        );
        if program_calls == 0 {
            sleep(Duration::from_millis(150));
            assert!(
                !repo.root.join(ARGS).exists(),
                "row {name} starts no program"
            );
        } else {
            let lines = wait_for_args(&repo.root, program_calls * 4);
            assert_eq!(calls(&lines), vec![call("001-a")], "row {name} calls");
        }
        assert!(!repo.root.join("openspec/changes/002-c").exists());
    }
}

/// Proves "Unreadable queue stops autopilot".
///
/// Covers: rust-plan/unreadable-queue-stops-autopilot
#[test]
fn unreadable_queue_stops_autopilot() {
    let repo = approved_repo("unreadable", 1);
    write(&repo.root, "openspec/queue.md", "## [a]\n");
    let queue_error = PlanFeature::new()
        .run(&Invocation::new(&repo.root, "queue", Vec::new()))
        .expect_err("the queue does not read");
    let FeatureError::Failed { message, .. } = queue_error else {
        panic!("queue gave {queue_error:?}, not a failed error");
    };
    let output = run_step(&repo.root, &["--autopilot"], &fake_worker()).expect("the step returns");
    assert_eq!(
        output.text,
        "Autopilot stopped: queue_unreadable \u{2014} osq queue approve\n"
    );
    let stop = repo.root.join("openspec/.run/autopilot-stop.md");
    let expected = format!(
        "---\nreason: queue_unreadable\nitem: \"\"\ncommand: osq queue approve\nat: {NOW_ISO}\n---\n{message}\n"
    );
    assert_eq!(
        fs::read_to_string(&stop).expect("the stop is written"),
        expected
    );
    assert_eq!(change_folders(&repo.root), Vec::<String>::new());
    let second = run_step(&repo.root, &["--autopilot"], &fake_worker()).expect("the step returns");
    assert_eq!(
        second.text,
        "Autopilot is stopped: queue_unreadable \u{2014} osq queue approve\n"
    );
    assert_eq!(
        fs::read_to_string(&stop).expect("the stop is kept"),
        expected
    );
}

/// Proves every row of "Autopilot step argument errors".
///
/// Covers: rust-plan/autopilot-step-argument-errors
#[test]
fn autopilot_step_argument_errors() {
    let root = scratch("argument_errors");
    for args in [vec!["--autopilot", "x"], vec!["x", "--autopilot"]] {
        let error = PlanFeature::at(NOW)
            .run(&Invocation::new(
                &root,
                "queue",
                args.iter().map(|arg| (*arg).to_owned()).collect(),
            ))
            .expect_err("the arguments are refused");
        assert_eq!(
            error.to_string(),
            "usage of queue: expected no arguments, got 2",
            "args {args:?}"
        );
        match error {
            FeatureError::Usage { command, .. } => assert_eq!(command, "queue"),
            other => panic!("args {args:?} gave {other:?}, not a usage error"),
        }
        assert!(!root.join("openspec").join(".run").exists());
    }
}
