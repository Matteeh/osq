//! Proves show and status name what a stacked approval waits for across trees.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Feature, Invocation};
use osq_feature_show::ShowFeature;

/// The marker that says this test runs in its own home.
const HOME_MARKER: &str = "OSQ_SHOW_WAITING_HOME";
/// The author and committer name every setup commit gets.
const NAME: &str = "osq";
/// The author and committer email every setup commit gets.
const EMAIL: &str = "osq@example.com";
/// The task every change holds.
const TASK: &str =
    "---\ntitle: When a runs, it works\nverify: \"true\"\nscope:\n  - src/a.ts\n---\n- [ ] a\n";

/// One row of "Waiting changes of a repository".
struct Row<'a> {
    /// The stacked approval id passed to `show`.
    id: &'a str,
    /// The expected trimmed `Status:` line.
    status: &'a str,
    /// The expected trimmed `Next:` line.
    next: &'a str,
    /// The next step `status` prints after `  next: `.
    status_next: &'a str,
}

/// The rows of "Waiting changes of a repository".
const ROWS: &[Row<'_>] = &[
    Row {
        id: "003",
        status: "Status: [blocked]",
        next: "Next: blocked (waiting for 001) — osq show 001",
        status_next: "blocked (waiting for 001) — osq show 001",
    },
    Row {
        id: "004",
        status: "Status: [blocked]",
        next: "Next: blocked (waiting for 001, 003) — osq show 001",
        status_next: "blocked (waiting for 001, 003) — osq show 001",
    },
    Row {
        id: "005",
        status: "Status: [pending]",
        next: "Next: running (no task runs right now) — osq show 005",
        status_next: "running (no task runs right now) — osq show 005",
    },
];

/// Proves every row of "Waiting changes of a repository".
///
/// Covers: rust-show/waiting-changes-of-a-repository
#[test]
fn waiting_changes_of_a_repository() {
    let Some(_home) = with_home("waiting_changes_of_a_repository") else {
        return;
    };
    let repo = build("waiting_changes_of_a_repository");
    let status = run_status(&repo.root);
    for row in ROWS {
        let output = run_show(&repo.root, &[row.id]);
        assert_eq!(line(&output, "Status: "), row.status, "{} status", row.id);
        assert_eq!(line(&output, "Next: "), row.next, "{} next", row.id);
        let expected = format!("  next: {}", row.status_next);
        assert!(
            status.lines().any(|line| line == expected),
            "status prints {expected} for {}",
            row.id
        );
    }
}

/// A scratch repository with its stacked approvals root.
struct Repo {
    /// The checkout on `main`.
    root: PathBuf,
}

/// Runs this test in a child whose `HOME` is a fresh scratch folder.
fn with_home(test: &str) -> Option<PathBuf> {
    if let Some(home) = std::env::var_os(HOME_MARKER) {
        return Some(PathBuf::from(home));
    }
    let home = scratch(&format!("{test}-home"));
    let status = Command::new(std::env::current_exe().expect("the test binary is known"))
        .args(["--exact", test, "--nocapture"])
        .env(HOME_MARKER, &home)
        .env("HOME", &home)
        .status()
        .expect("the child starts");
    assert!(status.success(), "the isolated-home child fails");
    None
}

/// Builds a scratch repository with the checkout, the worktree and the stacked approvals.
fn build(test: &str) -> Repo {
    let base = scratch(test);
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
    add_change(
        &root.join("openspec/changes/001-a"),
        &proposal("[]"),
        Some("sealed\n"),
        None,
    );
    git(&root, &base, &["add", "-A"]);
    git(&root, &base, &["commit", "-q", "-m", "fixture"]);
    fs::create_dir_all(&worktree_root).expect("the worktree root is created");
    let worktree = worktree_root.join("002-b");
    git(
        &root,
        &base,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "osq/002-b",
            worktree.to_str().expect("the worktree path is text"),
        ],
    );
    add_change(
        &worktree.join("openspec/changes/archive/002-b"),
        &proposal("[]"),
        Some("sealed\n"),
        None,
    );
    git(&worktree, &base, &["add", "-A"]);
    git(&worktree, &base, &["commit", "-q", "-m", "002-b"]);
    let stacked = worktree_root.join("repo").join(".stacked");
    add_stacked(&stacked, "003-c", &proposal("[\"001\"]"), None);
    add_stacked(
        &stacked,
        "004-d",
        &proposal("[]"),
        Some("001-a sealed overlap x\n002-b sealed overlap x\n003-c sealed overlap x\n"),
    );
    add_stacked(&stacked, "005-e", &proposal("[\"002\"]"), None);
    Repo {
        root: fs::canonicalize(root).expect("the checkout resolves"),
    }
}

/// The proposal every scratch change writes.
fn proposal(depends_on: &str) -> String {
    format!(
        "---\ntitle: A works\nverify: \"true\"\ndepends_on: {depends_on}\n---\n## Goal\n\nA works.\n"
    )
}

/// Writes one change folder with its proposal, task, seal and stacked-on lines.
fn add_change(folder: &Path, proposal_text: &str, approved: Option<&str>, lines: Option<&str>) {
    write(&folder.join("proposal.md"), proposal_text);
    write(&folder.join("tasks/1.md"), TASK);
    if let Some(seal) = approved {
        write(&folder.join(".run/approved"), seal);
    }
    if let Some(text) = lines {
        write(&folder.join(".run/stacked-on"), text);
    }
}

/// Writes one approved stacked approval with its `.run/stacked-on` lines.
fn add_stacked(stacked: &Path, folder: &str, proposal_text: &str, lines: Option<&str>) {
    let copy = stacked.join(folder).join("openspec/changes").join(folder);
    add_change(&copy, proposal_text, Some("sealed\n"), lines);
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

/// A fresh scratch folder under one test name.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("show_waiting")
        .join(name);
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
