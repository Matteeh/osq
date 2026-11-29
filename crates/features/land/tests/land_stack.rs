//! Proves a three-change stack lands in order and that landing out of order
//! refuses while the base has not landed.

mod support;

use std::fs;

use support::{ChangeTree, LandRepo};

/// Adds a worktree change cut from `base`, writing `line` to `src/one.txt` and
/// archiving its change with an optional `stacked_on` base.
fn add_stacked(
    repo: &LandRepo,
    folder: &str,
    base: &str,
    line: &str,
    stacked_on: Option<&str>,
) -> ChangeTree {
    let path = repo.scratch().join("worktrees").join(folder);
    fs::create_dir_all(path.parent().expect("the worktree has a parent"))
        .expect("the worktree's folder is created");
    let branch = format!("osq/{folder}");
    repo.git(
        repo.checkout(),
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &branch,
            path.to_str().expect("the worktree path is text"),
            base,
        ],
    );
    let change = ChangeTree {
        folder: folder.to_owned(),
        path: fs::canonicalize(path).expect("the worktree resolves"),
    };
    repo.write(&change.path, "src/one.txt", format!("{line}\n"));
    repo.commit(&change.path, "write the line", &["src/one.txt"]);
    let archive = format!("openspec/changes/archive/{folder}");
    repo.write(
        &change.path,
        &format!("{archive}/proposal.md"),
        format!("---\ntitle: {folder}\nverify: \"true\"\n---\n## Goal\n\n{folder}.\n"),
    );
    if let Some(base) = stacked_on {
        repo.write(
            &change.path,
            &format!("{archive}/.run/stacked-on"),
            format!("{base} sha256:x\n"),
        );
    }
    repo.commit_all(&change.path, &format!("archive {folder}"));
    change
}

/// Builds the three-change stack of "Three-change stack lands in order".
fn build_stack(repo: &LandRepo) {
    add_stacked(repo, "001-a", "main", "a", None);
    add_stacked(repo, "002-b", "osq/001-a", "b", Some("001-a"));
    add_stacked(repo, "003-c", "osq/002-b", "c", Some("002-b"));
}

/// Proves "Three-change stack lands in order".
///
/// Covers: rust-land/three-change-stack-lands-in-order
#[test]
fn three_change_stack_lands_in_order() {
    let repo = LandRepo::new("land-stack-in-order");
    build_stack(&repo);
    let before = repo.head(repo.checkout());
    for (query, folder) in [("1", "001-a"), ("2", "002-b"), ("3", "003-c")] {
        let output = repo
            .run(query)
            .unwrap_or_else(|error| panic!("land {query}: {error}"));
        assert!(
            output.text.starts_with(&format!("Landed {folder} as ")),
            "land {query}: {}",
            output.text
        );
    }
    assert_eq!(
        repo.read(repo.checkout(), "src/one.txt"),
        "c\n",
        "the default branch holds the top change's line"
    );
    let commits = repo.git(repo.checkout(), &["rev-list", &format!("{before}..main")]);
    let commits: Vec<&str> = commits.split_whitespace().collect();
    assert_eq!(commits.len(), 3, "main gained exactly three commits");
    for commit in commits {
        let parents = repo.git(
            repo.checkout(),
            &["rev-list", "--parents", "-n", "1", commit],
        );
        assert_eq!(
            parents.split_whitespace().count(),
            2,
            "{commit} has one parent"
        );
    }
    let sync = repo.branch_head("osq/002-b");
    let parents: Vec<String> = repo
        .git(
            repo.checkout(),
            &["rev-list", "--parents", "-n", "1", &sync],
        )
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    assert_eq!(parents.len(), 3, "the sync commit has two parents");
    let subject = repo.git(repo.checkout(), &["log", "-1", "--format=%s", &parents[2]]);
    assert_eq!(
        subject.trim(),
        "osq: 002 bridge main",
        "the sync commit's second parent is the bridge"
    );
}

/// Proves "Stack landed out of order".
///
/// Covers: rust-land/stack-landed-out-of-order
#[test]
fn stack_landed_out_of_order() {
    let repo = LandRepo::new("land-stack-out-of-order");
    build_stack(&repo);
    let before = repo.head(repo.checkout());
    let error = repo
        .run("2")
        .expect_err("a change whose base has not landed refuses");
    assert_eq!(
        error.to_string(),
        "land failed: 002-b is stacked on 001-a, which has not landed; land 001-a first"
    );
    assert_eq!(
        repo.head(repo.checkout()),
        before,
        "main stays where it was"
    );
}
