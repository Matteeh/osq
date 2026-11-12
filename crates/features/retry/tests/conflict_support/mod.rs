//! Helpers for the retry feature's conflict reaction tests.
//!
//! Each test binary compiles this module on its own, so some helpers are
//! unused in a given binary even though another test uses them.
#![allow(
    dead_code,
    reason = "several test binaries include the module and each uses only some of its items"
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::event::{ConflictFoundData, Envelope, Event};
use osq_core::{Feature, FeatureError, Output, Reaction, parse_event_line};
use osq_feature_retry::RetryFeature;
use osq_kernel_storage::change_folder_seal;

use crate::support::{scratch, tree, write};

/// The author every scratch repository's commits carry.
const AUTHOR: &str = "osq <osq@example.com>";

/// The date every scratch repository's commits carry.
const DATE: &str = "2026-10-22T10:00:00Z";

/// The fixed time every conflict event carries.
const AT: &str = "2026-10-22T10:00:00.000Z";

/// The branch every scratch worktree checks out.
const BRANCH: &str = "osq/001-a";

/// The change folder every scratch worktree holds.
const FOLDER: &str = "001-a";

/// Files `main` holds before either side changes one.
const BASE: [&str; 3] = ["src/alpha.txt", "src/beta.txt", "src/gamma.txt"];

/// One scratch repository with an osq worktree and its change folder.
pub struct ConflictRepo {
    /// The project root, which is the checkout repository.
    pub root: PathBuf,
    /// The checkout's repository under `root/repo`.
    pub repo: PathBuf,
    /// The osq worktree under `root/trees/001-a`.
    pub worktree: PathBuf,
    /// The change folder inside the worktree.
    pub change: PathBuf,
}

/// Builds a repository with `main`, an osq worktree and a `001-a` change.
pub fn build(
    group: &str,
    name: &str,
    branch_files: &[(&str, &str)],
    main_files: &[(&str, &str)],
    done_tasks: &[&str],
    main_commits: bool,
) -> ConflictRepo {
    let root = scratch(group, name);
    let repo = root.join("repo");
    fs::create_dir_all(repo.join("src")).expect("the source folder is created");
    git(&repo, &["init", "-q", "-b", "main"]);
    write(
        &repo,
        "osq.toml",
        format!("[vcs]\nenabled = true\nauthor = \"{AUTHOR}\"\n"),
    );
    for file in BASE {
        write(&repo, file, "base\n");
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "base"]);
    let worktree = root.join("trees").join(FOLDER);
    fs::create_dir_all(worktree.parent().expect("the worktree has a parent"))
        .expect("the trees folder is created");
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            BRANCH,
            worktree.to_str().expect("the worktree path is UTF-8"),
            "main",
        ],
    );
    let change = worktree.join("openspec/changes").join(FOLDER);
    write(&change, "proposal.md", "# 001 a\n");
    write_tasks(&change);
    let seal = change_folder_seal(&change).expect("the change folder seals");
    write(&change, ".run/approved", format!("{}\n", seal.as_str()));
    git(&worktree, &["add", "-A"]);
    git(&worktree, &["commit", "-q", "-m", "osq: 001 approved"]);
    for (path, text) in branch_files {
        write(&worktree, path, text);
    }
    for task in done_tasks {
        write(&change, &format!(".run/done/{task}"), "");
    }
    git(&worktree, &["add", "-A"]);
    git(&worktree, &["commit", "-q", "-m", "osq: 001 work"]);
    if main_commits {
        for (path, text) in main_files {
            write(&repo, path, text);
        }
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "main work"]);
    }
    ConflictRepo {
        root: repo.clone(),
        repo,
        worktree,
        change,
    }
}

/// Writes the three task files the owned-conflict repository describes.
fn write_tasks(change: &Path) {
    let scopes = [
        ("1", "src/alpha.txt"),
        ("2", "src/beta.txt"),
        ("3", "src/gamma.txt"),
    ];
    for (id, scope) in scopes {
        write(
            change,
            &format!("tasks/{id}.md"),
            format!("---\ntitle: Task {id}\nverify: true\nscope:\n  - {scope}\n---\n"),
        );
    }
}

/// Runs git in a folder with the fixed identity, giving its standard output.
pub fn git(repo: &Path, args: &[&str]) -> String {
    let output = command(repo, args);
    assert!(
        output.status.success(),
        "git {args:?}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("git writes UTF-8")
}

/// Runs git in a folder, giving whether it exited successfully.
pub fn git_ok(repo: &Path, args: &[&str]) -> bool {
    command(repo, args).status.success()
}

/// Runs one git command with the fixed identity.
fn command(repo: &Path, args: &[&str]) -> std::process::Output {
    Command::new("git")
        .args(args)
        .current_dir(repo)
        .env("GIT_AUTHOR_DATE", DATE)
        .env("GIT_COMMITTER_DATE", DATE)
        .env("GIT_AUTHOR_NAME", "osq")
        .env("GIT_AUTHOR_EMAIL", "osq@example.com")
        .env("GIT_COMMITTER_NAME", "osq")
        .env("GIT_COMMITTER_EMAIL", "osq@example.com")
        .output()
        .expect("git starts")
}

/// A `conflict_found` event for one branch and its paths.
pub fn event(against: &str, paths: &[&str]) -> Envelope {
    Envelope {
        timestamp: AT.to_owned(),
        event: Event::ConflictFound(ConflictFoundData {
            against: against.to_owned(),
            paths: paths.iter().map(|path| (*path).to_owned()).collect(),
        }),
    }
}

/// Runs the retry feature's reaction for one conflict event.
pub fn react(project: &ConflictRepo, envelope: &Envelope) -> Result<Output, FeatureError> {
    RetryFeature.react(&Reaction::new(&project.root, &project.change, envelope))
}

/// Every file under the change folder's `.run`, keyed relative to it.
pub fn run_tree(change: &Path) -> BTreeMap<String, Vec<u8>> {
    tree(change)
        .into_iter()
        .filter(|(path, _)| path.starts_with(".run/"))
        .collect()
}

/// Every event line of one target's stream, parsed.
pub fn event_lines(change: &Path, target: &str) -> Vec<Envelope> {
    fs::read_to_string(
        change
            .join(".run")
            .join("events")
            .join(format!("{target}.jsonl")),
    )
    .expect("the event file reads")
    .lines()
    .filter_map(|line| parse_event_line(line).ok())
    .collect()
}
