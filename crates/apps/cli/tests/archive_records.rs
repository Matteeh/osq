//! Proves the loop and a retry archive a change without osq's bookkeeping.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use osq_cli::{features, run_cli};
use osq_core::{Event, parse_event_line};
use osq_kernel_loop::{LaneMode, Loop, LoopSetup};
use osq_kernel_storage::change_folder_seal;

/// The change folder name every case archives.
const FOLDER: &str = "001-a";

/// The branch an osq worktree holds for the change.
const BRANCH: &str = "osq/001-a";

/// The active change folder relative to the worktree.
const CHANGE: &str = "openspec/changes/001-a";

/// The archived change folder relative to the worktree.
const ARCHIVED: &str = "openspec/changes/archive/001-a";

/// The author the config records for osq's commits.
const AUTHOR: &str = "Osq Bot <bot@example.com>";

/// The time every loop pass reads.
const NOW_MS: i64 = 1_800_000_000_000;

/// The change's proposal, with a verify that passes and manual land mode.
const PROPOSAL: &str = "---\ntitle: Archive through the loop\ndepends_on: []\nland: manual\nverify: \"true\"\n---\n## Goal\n\nArchive this change in one commit.\n\n## Verify\n\n`true`\n";

/// The change's one task, with a verify that passes.
const TASK_FILE: &str = "---\ntitle: When archived, it is clean\nverify: \"true\"\nverify_starts: any\nscope:\n  - src/**\nentry: []\n---\n## Acceptance\n\n- [ ] When archived, it is clean\n";

/// The change's task list.
const TASKS: &str = "# Tasks\n\n## 1. A\n\n- [x] 1. When archived, it is clean\n";

/// The task's committed done event.
const DONE_EVENT: &str =
    "{\"type\":\"done\",\"timestamp\":\"2026-01-01T00:00:02.000Z\",\"data\":{\"task\":\"1\"}}\n";

/// The task's done marker.
const DONE_MARKER: &str = "---\nscope_hash: sha256:00\n---\n";

/// The bookkeeping files committed in the "committed before" case.
const BOOKKEEPING: [(&str, &str); 3] = [
    (
        ".run/delivery.lock",
        "{\"kind\":\"command\",\"pid\":4242,\"since\":1000}\n",
    ),
    (".run/delivered/archive", "{}\n"),
    (".run/delivered/.approve.tmp", "{}\n"),
];

/// One scratch repository and the worktree that holds its change.
struct Fixture {
    /// The repository root that holds the osq worktree.
    repo: PathBuf,
    /// The worktree on `osq/001-a`.
    worktree: PathBuf,
}

/// Proves a fresh change archives in one commit without bookkeeping.
///
/// Covers: rust-cli/archive-commit-without-bookkeeping
#[test]
fn fresh_archive_has_no_bookkeeping() {
    let fixture = build("fresh", false);
    run_passes(&fixture.repo, "fresh");
    assert_archived_tip(&fixture.worktree, "fresh");
}

/// Proves previously committed bookkeeping leaves the archive commit.
///
/// Covers: rust-cli/archive-commit-without-bookkeeping
#[test]
fn committed_bookkeeping_leaves_the_archive_commit() {
    let fixture = build("committed-before", true);
    run_passes(&fixture.repo, "committed-before");
    assert_archived_tip(&fixture.worktree, "committed-before");
}

/// Proves a retried failed archive commit also leaves no bookkeeping.
///
/// Covers: rust-cli/archive-commit-without-bookkeeping
#[test]
fn retried_archive_has_no_bookkeeping() {
    let fixture = build("retried", false);
    refusing_hook(&fixture.repo);
    let refused = run_cli(&features(), &fixture.repo, &args(&["archive", "1"]));
    assert_eq!(refused.code, 1, "the refused archive exits 1");
    fs::remove_file(fixture.repo.join(".git/hooks/pre-commit"))
        .expect("the refusing hook is removed");
    let retried = run_cli(&features(), &fixture.repo, &args(&["retry", "1", "change"]));
    assert_eq!(retried.code, 0, "the retry exits 0: {}", retried.stderr);
    assert_archived_tip(&fixture.worktree, "retried");
}

/// Runs two passes of the loop, waiting for each pass's lanes.
fn run_passes(repo: &Path, case: &str) {
    let mut loop_ = Loop::new(LoopSetup {
        root: repo.to_path_buf(),
        registry: features,
        lane_mode: LaneMode::UntilStopped,
    });
    for _ in 0..2 {
        loop_.pass(NOW_MS).expect("the pass runs");
        assert!(
            loop_.wait_lanes(Duration::from_secs(10)),
            "{case}: the lanes finish"
        );
    }
}

/// Asserts the tip commit archived the change and holds no bookkeeping.
fn assert_archived_tip(worktree: &Path, case: &str) {
    let listing = git(worktree, &["ls-tree", "-r", "--name-only", "HEAD"]);
    let paths: Vec<&str> = listing.lines().collect();
    let proposal = format!("{ARCHIVED}/proposal.md");
    assert!(
        paths.contains(&proposal.as_str()),
        "{case}: the archive is committed"
    );
    let active = format!("{CHANGE}/proposal.md");
    assert!(
        !paths.contains(&active.as_str()),
        "{case}: the active change is gone"
    );
    for path in &paths {
        for marker in ["/delivery.lock", "/delivered/", "/.gitignore", ".tmp"] {
            assert!(
                !path.contains(marker),
                "{case}: the tip holds no {marker}: {path}"
            );
        }
    }
    let events = git(
        worktree,
        &["show", &format!("HEAD:{ARCHIVED}/.run/events/change.jsonl")],
    );
    let archived = events
        .lines()
        .filter(|line| {
            matches!(
                parse_event_line(line),
                Ok(envelope) if matches!(envelope.event, Event::Archived(_))
            )
        })
        .count();
    assert_eq!(
        archived, 1,
        "{case}: the change stream holds exactly one archived event"
    );
    assert_eq!(
        git(worktree, &["status", "--porcelain"]),
        "",
        "{case}: the worktree is clean"
    );
}

/// Builds the scratch repository and its committed worktree change.
fn build(name: &str, committed_before: bool) -> Fixture {
    let scratch = scratch(name);
    let repo = scratch.join("repo");
    fs::create_dir_all(&repo).expect("the repository folder is created");
    git(&repo, &["init", "-q", "-b", "main"]);
    configure_identity(&repo);
    write(&repo, "osq.toml", config_text(&scratch));
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    let worktree = scratch.join("trees").join(FOLDER);
    fs::create_dir_all(worktree.parent().expect("the tree has a parent"))
        .expect("the trees folder is created");
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            BRANCH,
            worktree.to_str().expect("the path is UTF-8"),
            "main",
        ],
    );
    let change = worktree.join(CHANGE);
    write_change(&change);
    if committed_before {
        write_bookkeeping(&change);
    }
    seal(&change);
    git(&worktree, &["add", "-A"]);
    git(&worktree, &["commit", "-q", "-m", "osq: 001 approved"]);
    Fixture { repo, worktree }
}

/// Sets the repository's local git identity and disables commit signing.
fn configure_identity(repo: &Path) {
    git(repo, &["config", "user.name", "Osq Tester"]);
    git(repo, &["config", "user.email", "tester@example.com"]);
    git(repo, &["config", "commit.gpgsign", "false"]);
}

/// The `osq.toml` every scratch repository holds.
fn config_text(scratch: &Path) -> String {
    let trees = scratch.join("trees");
    format!(
        "[executor]\nharness = \"pi\"\n\n[pi]\nbin = \"/nonexistent/osq-pi\"\n\n[vcs]\nenabled = true\nauthor = \"{AUTHOR}\"\nworktreeRoot = \"{}\"\n",
        trees.display()
    )
}

/// Writes the change's files before the approval marker and commit.
fn write_change(change: &Path) {
    write(change, "proposal.md", PROPOSAL);
    write(change, "tasks/1.md", TASK_FILE);
    write(change, "tasks.md", TASKS);
    write(change, ".run/events/1.jsonl", DONE_EVENT);
    write(change, ".run/done/1", DONE_MARKER);
}

/// Writes the bookkeeping files committed before the loop runs.
fn write_bookkeeping(change: &Path) {
    for (path, contents) in BOOKKEEPING {
        write(change, path, contents);
    }
}

/// Seals the change folder and writes its approval marker.
fn seal(change: &Path) {
    let seal = change_folder_seal(change).expect("the change folder seals");
    write(change, ".run/approved", format!("{}\n", seal.as_str()));
}

/// Writes an executable `pre-commit` hook that refuses every commit.
fn refusing_hook(repo: &Path) {
    let hook = repo.join(".git").join("hooks").join("pre-commit");
    write_file(&hook, "#!/bin/sh\nexit 1\n");
    set_executable(&hook);
}

/// Makes a hook executable.
#[cfg(unix)]
fn set_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("the hook is executable");
}

/// Makes a hook executable on a platform without Unix modes.
#[cfg(not(unix))]
fn set_executable(path: &Path) {
    let _ = path;
}

/// A fresh scratch root under `CARGO_TARGET_TMPDIR`, named after its case.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("archive_records")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    fs::canonicalize(root).expect("the scratch root canonicalizes")
}

/// Writes one file under `root`, creating its folders.
fn write(root: &Path, relative: &str, contents: impl AsRef<[u8]>) {
    write_file(&root.join(relative), contents);
}

/// Writes one file at `path`, creating its parent folders.
fn write_file(path: &Path, contents: impl AsRef<[u8]>) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the file's folders are created");
    }
    fs::write(path, contents).expect("the file is written");
}

/// Runs git in `cwd` with isolated config and gives its standard output.
fn git(cwd: &Path, args: &[&str]) -> String {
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

/// The command line's arguments as owned strings.
fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}
