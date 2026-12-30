//! Proves the publishing land that keeps a server's `origin` up to date.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use osq_core::{FeatureError, Output};
use support::{LandRepo, run_args, scratch};

/// Runs `land <query> --publish` at the repository's checkout.
fn publish(repo: &LandRepo, query: &str) -> Result<Output, FeatureError> {
    run_args(repo.checkout(), "land", &[query, "--publish"])
}

/// Creates a bare `origin.git` in the scratch folder, adds it as `origin` and
/// pushes `main` to it, giving its path.
fn with_origin(repo: &LandRepo) -> PathBuf {
    let origin = repo.scratch().join("origin.git");
    let _ = repo.git(repo.scratch(), &["init", "--bare", "origin.git"]);
    let _ = repo.git(&origin, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    let origin_text = origin.to_str().expect("the origin path is UTF-8");
    let _ = repo.git(repo.checkout(), &["remote", "add", "origin", origin_text]);
    let _ = repo.git(repo.checkout(), &["push", "-q", "origin", "main"]);
    origin
}

/// Clones `origin` into a folder called `name` under the scratch folder.
fn clone_origin(repo: &LandRepo, name: &str, origin: &Path) -> PathBuf {
    let origin_text = origin.to_str().expect("the origin path is UTF-8");
    let _ = repo.git(repo.scratch(), &["clone", "-q", origin_text, name]);
    repo.scratch().join(name)
}

/// Writes one file in `dir`, commits it and gives the new HEAD commit.
fn commit_in(repo: &LandRepo, dir: &Path, relative: &str, contents: &str, message: &str) -> String {
    repo.write(dir, relative, contents);
    repo.commit(dir, message, &[relative]);
    repo.head(dir)
}

/// The commit bare `origin`'s `branch` names.
fn origin_head(repo: &LandRepo, origin: &Path, branch: &str) -> String {
    repo.git(origin, &["rev-parse", &format!("refs/heads/{branch}")])
        .trim()
        .to_owned()
}

/// The commit a land output names on its `Landed` line.
fn landed_commit(output: &str) -> String {
    output
        .lines()
        .find_map(|line| line.split_once(" as ").map(|(_, commit)| commit.to_owned()))
        .expect("the output names the land commit")
}

/// The commit's parent in `repo`'s checkout.
fn parent_of(repo: &LandRepo, commit: &str) -> String {
    let line = repo.git(
        repo.checkout(),
        &["rev-list", "--parents", "-n", "1", commit],
    );
    line.split_whitespace()
        .nth(1)
        .expect("the commit has a parent")
        .to_owned()
}

/// Proves "Server land publishes".
///
/// Covers: rust-land/server-land-publishes
#[test]
fn server_land_publishes() {
    let repo = LandRepo::new("publish_server_land");
    let origin = with_origin(&repo);
    repo.add_fixture_change();
    let other = clone_origin(&repo, "publisher", &origin);
    let pushed = commit_in(&repo, &other, "remote.txt", "remote\n", "remote work");
    let _ = repo.git(&other, &["push", "-q", "origin", "main"]);

    let first = publish(&repo, "1").expect("the first publish lands").text;
    let lines: Vec<&str> = first.lines().collect();
    assert_eq!(lines[0], "Updated main to origin/main", "{first}");
    let commit = lines[1]
        .strip_prefix("Pushed ")
        .and_then(|rest| rest.strip_suffix(" to origin/main"))
        .expect("the second line is the push line");
    assert!(
        lines[2].starts_with("Landed 001-alpha-orders as "),
        "{first}"
    );
    assert_eq!(origin_head(&repo, &origin, "main"), commit);
    assert_eq!(parent_of(&repo, commit), pushed);

    let second = publish(&repo, "1")
        .expect("the second publish reports the landed change")
        .text;
    assert!(
        second.contains("001-alpha-orders has already landed"),
        "{second}"
    );
    assert!(!second.contains("Updated "), "{second}");
    assert!(!second.contains("Pushed "), "{second}");
    assert_eq!(origin_head(&repo, &origin, "main"), commit);
}

/// Proves "Server publishes a landed change".
///
/// Covers: rust-land/server-publishes-a-landed-change
#[test]
fn server_publishes_a_landed_change() {
    let repo = LandRepo::new("publish_landed_change");
    let origin = with_origin(&repo);
    repo.add_fixture_change();
    let plain = repo.run("1").expect("the plain land succeeds").text;
    let commit = landed_commit(&plain);
    assert_ne!(origin_head(&repo, &origin, "main"), commit);

    let output = publish(&repo, "1")
        .expect("the publish pushes the landed commit")
        .text;
    assert!(
        output.starts_with(&format!("Pushed {commit} to origin/main\n")),
        "{output}"
    );
    assert!(
        output
            .lines()
            .nth(1)
            .is_some_and(|line| line.contains("001-alpha-orders has already landed")),
        "{output}"
    );
    assert_eq!(origin_head(&repo, &origin, "main"), commit);
}

/// Proves "Server land stops" when the two branches have diverged.
///
/// Covers: rust-land/server-land-stops
#[test]
fn server_land_stops_on_diverged_branches() {
    let repo = LandRepo::new("publish_diverged");
    let origin = with_origin(&repo);
    repo.add_fixture_change();
    let other = clone_origin(&repo, "diverged-other", &origin);
    let pushed = commit_in(&repo, &other, "remote.txt", "remote\n", "remote work");
    let _ = repo.git(&other, &["push", "-q", "origin", "main"]);
    repo.main_file("local.txt", "local\n", "local work");
    let local = repo.head(repo.checkout());

    let error = publish(&repo, "1")
        .expect_err("the publish refuses diverged branches")
        .to_string();
    assert_eq!(
        error,
        "land failed: main and origin/main have diverged; nothing was landed. Merge origin/main into main on the server, then run osq land 1 again"
    );
    assert_eq!(repo.head(repo.checkout()), local);
    assert_eq!(origin_head(&repo, &origin, "main"), pushed);
}

/// Proves "Server land stops" when origin changes a file with an uncommitted edit.
///
/// Covers: rust-land/server-land-stops
#[test]
fn server_land_stops_on_uncommitted_edits() {
    let repo = LandRepo::new("publish_blocked");
    let origin = with_origin(&repo);
    repo.add_fixture_change();
    let other = clone_origin(&repo, "blocked-other", &origin);
    let pushed = commit_in(&repo, &other, "notes.txt", "remote\n", "remote notes");
    let _ = repo.git(&other, &["push", "-q", "origin", "main"]);
    repo.write(repo.checkout(), "notes.txt", "mine\n");
    let local = repo.head(repo.checkout());

    let error = publish(&repo, "1")
        .expect_err("the publish refuses the blocked update")
        .to_string();
    assert_eq!(
        error,
        "land failed: Could not update main to origin/main, which changes files with uncommitted edits: notes.txt; nothing was landed"
    );
    assert_eq!(repo.head(repo.checkout()), local);
    assert_eq!(repo.read(repo.checkout(), "notes.txt"), "mine\n");
    assert_eq!(origin_head(&repo, &origin, "main"), pushed);
}

/// Proves "Server land stops" on another checkout branch.
///
/// Covers: rust-land/server-land-stops
#[test]
fn server_land_stops_on_another_branch() {
    let repo = LandRepo::new("publish_branch");
    let origin = with_origin(&repo);
    repo.add_fixture_change();
    let _ = repo.git(repo.checkout(), &["checkout", "-q", "-b", "feature"]);
    let before = repo.head(repo.checkout());

    let error = publish(&repo, "1")
        .expect_err("the publish refuses another branch")
        .to_string();
    assert_eq!(
        error,
        "land failed: osq land runs on main; the checkout is on feature"
    );
    assert_eq!(
        repo.git(repo.checkout(), &["rev-parse", "--abbrev-ref", "HEAD"])
            .trim(),
        "feature"
    );
    assert_eq!(repo.head(repo.checkout()), before);
    assert_eq!(origin_head(&repo, &origin, "main"), before);
}

/// Proves "Server land stops" when an origin hook refuses the push.
///
/// Covers: rust-land/server-land-stops
#[test]
fn server_land_stops_on_a_refusing_hook() {
    let repo = LandRepo::new("publish_hook");
    let origin = with_origin(&repo);
    repo.add_fixture_change();
    let hook = origin.join("hooks/pre-receive");
    std::os::unix::fs::symlink("/bin/false", &hook).expect("the hook is installed");
    let before = repo.head(repo.checkout());

    let error = publish(&repo, "1")
        .expect_err("the hook refuses the push")
        .to_string();
    assert!(error.starts_with("land failed: "), "{error}");
    assert!(error.contains("push --porcelain origin"), "{error}");
    assert!(
        error.contains("[remote rejected]") || error.contains("pre-receive hook declined"),
        "{error}"
    );
    assert_eq!(repo.head(repo.checkout()), before);
    assert_eq!(origin_head(&repo, &origin, "main"), before);
}

/// Proves "Server land stops" when origin cannot be reached.
///
/// Covers: rust-land/server-land-stops
#[test]
fn server_land_stops_when_origin_is_unreachable() {
    let repo = LandRepo::new("publish_unreachable");
    repo.add_fixture_change();
    let missing = repo.scratch().join("missing.git");
    let missing_text = missing.to_str().expect("the missing path is UTF-8");
    let _ = repo.git(repo.checkout(), &["remote", "add", "origin", missing_text]);
    let before = repo.head(repo.checkout());

    let error = publish(&repo, "1")
        .expect_err("the missing origin stops the publish")
        .to_string();
    assert!(
        error.starts_with("land failed: Could not fetch origin/main; nothing was landed\n"),
        "{error}"
    );
    assert!(error.contains("failed:"), "{error}");
    assert_eq!(repo.head(repo.checkout()), before);
}

/// Proves "Origin moves during a land".
///
/// Covers: rust-land/origin-moves-during-a-land
#[test]
fn origin_moves_during_a_land() {
    let repo = LandRepo::new("publish_origin_moves");
    let origin = with_origin(&repo);
    repo.add_fixture_change();
    let pusher = clone_origin(&repo, "first-mover", &origin);
    let first = commit_in(&repo, &pusher, "first.txt", "first\n", "first remote");
    let _ = repo.git(&pusher, &["push", "-q", "origin", "main"]);
    let mover = clone_origin(&repo, "second-mover", &origin);
    let moved_commit = commit_in(&repo, &mover, "moved.txt", "moved\n", "moved remote");
    let hook = repo.git_path("hooks/post-merge");
    let script = format!(
        "#!/bin/sh\nunset $(git rev-parse --local-env-vars)\ngit -C '{}' push -q origin main\n",
        mover.display()
    );
    repo.write(repo.checkout(), ".git/hooks/post-merge", script);
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("the hook is executable");

    let error = publish(&repo, "1")
        .expect_err("the moved origin refuses the push")
        .to_string();
    assert_eq!(
        error,
        "land failed: origin/main moved while landing; run osq land 1 again"
    );
    assert_eq!(repo.head(repo.checkout()), first);
    assert_eq!(origin_head(&repo, &origin, "main"), moved_commit);

    let second = publish(&repo, "1").expect("the second publish lands").text;
    let commit = landed_commit(&second);
    assert!(
        second.starts_with("Updated main to origin/main\n"),
        "{second}"
    );
    assert!(
        second.contains(&format!("Pushed {commit} to origin/main")),
        "{second}"
    );
    assert_eq!(origin_head(&repo, &origin, "main"), commit);
    assert_eq!(parent_of(&repo, &commit), moved_commit);
}

/// Proves the publishing land's argument errors before it reads any file.
///
/// Covers: rust-land/land-argument-errors
#[test]
fn publish_argument_errors() {
    let root = scratch("publish_arguments");
    let cases: [(&[&str], &str); 5] = [
        (&[], "usage of land: expected one change id, got 0"),
        (&["1", "2"], "usage of land: expected one change id, got 2"),
        (
            &["--publish", "1"],
            "usage of land: expected one change id, got 2",
        ),
        (
            &["1", "--publish", "x"],
            "usage of land: expected one change id, got 3",
        ),
        (
            &["1", "--other"],
            "usage of land: expected one change id, got 2",
        ),
    ];
    for (args, expected) in cases {
        let error = run_args(&root, "land", args).expect_err("the invocation fails");
        assert_eq!(error.to_string(), expected, "land {args:?}");
        match &error {
            FeatureError::Usage { command, .. } => assert_eq!(command, "land"),
            other => panic!("land {args:?}: expected a usage error, got {other:?}"),
        }
    }
    for command in ["sync", "message"] {
        let error =
            run_args(&root, command, &["1", "--publish"]).expect_err("the extra argument fails");
        assert_eq!(
            error.to_string(),
            format!("usage of {command}: expected one change id, got 2")
        );
    }
    assert_eq!(
        fs::read_dir(&root).expect("the root reads").count(),
        0,
        "the root still holds no files"
    );
}
