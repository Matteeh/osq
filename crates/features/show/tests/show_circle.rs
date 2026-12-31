//! Proves show and status name a circle of stacked approvals, and what comes before it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Feature, Invocation};
use osq_feature_show::ShowFeature;

/// The marker that says this test runs in its own home.
const HOME_MARKER: &str = "OSQ_SHOW_CIRCLE_HOME";
/// The test that runs `show` and `status` on the circle repository.
const CIRCLE_TEST: &str = "next_step_in_a_circle";
/// The test that runs `show` when steering or a running task is present.
const PRECEDENCE_TEST: &str = "steering_and_running_come_before_a_circle";
/// The author and committer name every setup commit gets.
const NAME: &str = "osq";
/// The author and committer email every setup commit gets.
const EMAIL: &str = "osq@example.com";
/// The proposal every stacked approval holds.
const PROPOSAL: &str = "---\ntitle: A works\nverify: \"true\"\n---\n## Goal\n\nA works.\n";
/// The task every stacked approval holds.
const TASK: &str =
    "---\ntitle: When a runs, it works\nverify: \"true\"\nscope:\n  - src/a.ts\n---\n- [ ] a\n";
/// The text after `Next: ` for a change in the circle.
const CIRCLE_NEXT: &str = "blocked (001, 002 wait for each other; after this command, wait for 001 to start, then approve 002 again) — osq reject 002 --reason \"waits in a circle\"";

/// A scratch repository with its stacked approvals root.
struct Repo {
    /// The checkout on `main`.
    root: PathBuf,
    /// The stacked approvals root under the scratch worktree root.
    stacked: PathBuf,
}

/// Proves the circle next step in the text, in JSON and in status.
///
/// Covers: rust-show/next-step-in-a-circle
#[test]
fn next_step_in_a_circle() {
    let Some(_home) = with_home(CIRCLE_TEST) else {
        return;
    };
    let repo = build(CIRCLE_TEST, "circle");

    let text = run_show(&repo.root, &["001"]);
    assert_eq!(
        line(&text, "Next: "),
        format!("Next: {CIRCLE_NEXT}"),
        "show 001 names the circle"
    );

    let json = run_show(&repo.root, &["001", "--json"]);
    let document: serde_json::Value = serde_json::from_str(&json).expect("the JSON parses");
    assert_eq!(document["next"]["state"], "blocked", "the next state");
    assert_eq!(
        document["next"]["command"], "osq reject 002 --reason \"waits in a circle\"",
        "the next command"
    );
    assert_eq!(
        document["next"]["detail"],
        "001, 002 wait for each other; after this command, wait for 001 to start, then approve 002 again",
        "the next detail"
    );

    let other = run_show(&repo.root, &["003"]);
    assert_eq!(
        line(&other, "Next: "),
        "Next: running (no task runs right now) — osq show 003",
        "show 003 is outside the circle"
    );

    let status = run_status(&repo.root);
    let circle_line = format!("  next: {CIRCLE_NEXT}");
    let count = status.lines().filter(|line| *line == circle_line).count();
    assert_eq!(count, 2, "status names the circle for 001-a and 002-b");
    assert!(
        status
            .lines()
            .any(|line| line == "  next: running (no task runs right now) — osq show 003"),
        "status runs 003-c"
    );
}

/// Proves steering and a running task come before the circle next step.
///
/// Covers: rust-show/steering-and-running-come-before-a-circle
#[test]
fn steering_and_running_come_before_a_circle() {
    let Some(_home) = with_home(PRECEDENCE_TEST) else {
        return;
    };
    let rows = [
        (
            "steering",
            ".run/regressed/change.md",
            "---\nreason: sync_conflict\n---\n",
            "Next: dead (needs steering) — osq plan 001",
        ),
        (
            "running",
            ".run/running/1.pid",
            "{\"pid\":4242,\"startedAt\":0}\n",
            "Next: running — osq show 001",
        ),
    ];
    for (row, relative, contents, expected) in rows {
        let repo = build(PRECEDENCE_TEST, row);
        let copy = repo.stacked.join("001-a").join("openspec/changes/001-a");
        write(&copy.join(relative), contents);
        let output = run_show(&repo.root, &["001"]);
        assert_eq!(
            line(&output, "Next: "),
            expected,
            "row {row} comes before the circle"
        );
    }
}

/// Runs this test in a child whose `HOME` is a fresh scratch folder.
fn with_home(test: &str) -> Option<PathBuf> {
    if let Some(home) = std::env::var_os(HOME_MARKER) {
        return Some(PathBuf::from(home));
    }
    let home = scratch(test, "home");
    let status = Command::new(std::env::current_exe().expect("the test binary is known"))
        .args(["--exact", test, "--nocapture"])
        .env(HOME_MARKER, &home)
        .env("HOME", &home)
        .status()
        .expect("the child starts");
    assert!(status.success(), "the isolated-home child fails");
    None
}

/// Builds a scratch repository whose stacked approvals wait in a circle.
fn build(test: &str, row: &str) -> Repo {
    let base = scratch(test, row);
    let root = base.join("repo");
    fs::create_dir_all(&root).expect("the checkout folder is created");
    git(&root, &base, &["init", "-q", "-b", "main"]);
    git(&root, &base, &["config", "user.name", NAME]);
    git(&root, &base, &["config", "user.email", EMAIL]);
    let worktree_root = base.join("w");
    write(
        &root.join("osq.toml"),
        &format!(
            "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\nworktreeRoot = \"{}\"\n",
            worktree_root.display()
        ),
    );
    write(&root.join("README.md"), "repo\n");
    git(&root, &base, &["add", "-A"]);
    git(&root, &base, &["commit", "-q", "-m", "fixture"]);
    let stacked = worktree_root.join("repo").join(".stacked");
    add_stacked(&stacked, "001-a", "002-b x overlap c");
    add_stacked(&stacked, "002-b", "001-a x");
    add_stacked(&stacked, "003-c", "001-a x");
    Repo {
        root: fs::canonicalize(root).expect("the checkout resolves"),
        stacked,
    }
}

/// Writes one approved stacked approval with its `.run/stacked-on` lines.
fn add_stacked(stacked: &Path, folder: &str, lines: &str) {
    let copy = stacked.join(folder).join("openspec/changes").join(folder);
    write(&copy.join("proposal.md"), PROPOSAL);
    write(&copy.join("tasks/1.md"), TASK);
    write(&copy.join(".run/approved"), "sha\n");
    write(&copy.join(".run/stacked-on"), &format!("{lines}\n"));
}

/// Runs `show` with the given arguments and gives its output text.
fn run_show(root: &Path, args: &[&str]) -> String {
    let args = args.iter().map(|arg| (*arg).to_owned()).collect();
    ShowFeature
        .run(&Invocation::new(root, "show", args))
        .expect("show runs")
        .text
}

/// Runs `status` and gives its output text.
fn run_status(root: &Path) -> String {
    ShowFeature
        .run(&Invocation::new(root, "status", Vec::new()))
        .expect("status runs")
        .text
}

/// The trimmed line that starts with `prefix`.
fn line(text: &str, prefix: &str) -> String {
    text.lines()
        .find(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line starts with {prefix}"))
        .trim()
        .to_owned()
}

/// Runs git in `dir` with isolated settings and the fixed identity.
fn git(dir: &Path, ceiling: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", ceiling)
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "maintenance.auto")
        .env("GIT_CONFIG_VALUE_0", "false")
        .env("GIT_AUTHOR_NAME", NAME)
        .env("GIT_AUTHOR_EMAIL", EMAIL)
        .env("GIT_COMMITTER_NAME", NAME)
        .env("GIT_COMMITTER_EMAIL", EMAIL)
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

/// A fresh scratch folder under one test and row name.
fn scratch(test: &str, row: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("show_circle")
        .join(test)
        .join(row);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch folder is created");
    fs::canonicalize(root).expect("the scratch folder resolves")
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}
