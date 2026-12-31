//! Proves one change's dependency states and a stacked approval's next step in
//! scratch git repositories with their own git identity.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::RegressionReason;
use osq_core::{DependencyState, StackCut};
use osq_kernel_config::{VcsConfig, load_config};
use osq_kernel_vcs::{GitVcs, read_dependency_state, read_stack_cut};

use support::Scratch;

/// The change every dependency read asks about.
const FOLDER: &str = "001-a";

/// One row of "Dependency states".
struct Row {
    /// A name for the scratch repository.
    name: &'static str,
    /// The row's setup after the base commit.
    setup: fn(&Scratch, &Path),
    /// The state the setup reads as.
    expected: DependencyState,
}

/// The scratch repository of "Dependency states" with its `[vcs]` settings.
fn repository(scratch: &Scratch) -> (PathBuf, VcsConfig, PathBuf) {
    let path = scratch.path().join("repo");
    let _ = scratch.git(
        scratch.path(),
        &[
            "init",
            "-b",
            "main",
            path.to_str().expect("the test path is UTF-8"),
        ],
    );
    let root = fs::canonicalize(path).expect("canonicalize the test path");
    let _ = scratch.git(&root, &["config", "user.name", "Osq Test"]);
    let _ = scratch.git(&root, &["config", "user.email", "osq@example.com"]);
    let worktrees = scratch.path().join("worktrees");
    scratch.write(
        "repo/osq.toml",
        format!(
            "[vcs]\nenabled = true\nauthor = \"Osq Bot <bot@example.com>\"\nworktreeRoot = \"{}\"\n",
            worktrees.display()
        ),
    );
    commit(scratch, &root, "base");
    let config = load_config(&root).expect("load the test config");
    (root, config.vcs, scratch.path().join("home"))
}

/// Commits everything under `root` with `message`.
fn commit(scratch: &Scratch, root: &Path, message: &str) {
    let _ = scratch.git(root, &["add", "-A"]);
    let _ = scratch.git(root, &["commit", "-m", message]);
}

/// Commits a branch-only change: creates `branch`, writes `files`, commits,
/// then checks `main` out again.
fn on_branch(scratch: &Scratch, root: &Path, branch: &str, files: &[(&str, &str)]) {
    let _ = scratch.git(root, &["checkout", "-q", "-b", branch]);
    write_and_commit(scratch, root, files);
}

/// Adds `files` to the existing `branch` and commits them, then checks `main`
/// out again.
fn on_existing_branch(scratch: &Scratch, root: &Path, branch: &str, files: &[(&str, &str)]) {
    let _ = scratch.git(root, &["checkout", "-q", branch]);
    write_and_commit(scratch, root, files);
}

/// Writes `files`, commits them, and checks `main` out again.
fn write_and_commit(scratch: &Scratch, root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        scratch.write(path, text);
    }
    commit(scratch, root, "change");
    let _ = scratch.git(root, &["checkout", "-q", "main"]);
}

/// Nothing beyond the base commit.
fn nothing(_scratch: &Scratch, _root: &Path) {}

/// The default branch holds the change's archive.
fn landed(scratch: &Scratch, root: &Path) {
    scratch.write(
        "repo/openspec/changes/archive/001-a/proposal.md",
        "archived\n",
    );
    commit(scratch, root, "archive");
}

/// The change's branch holds its approved change.
fn approved(scratch: &Scratch, root: &Path) {
    on_branch(
        scratch,
        root,
        "osq/001-a",
        &[("repo/openspec/changes/001-a/.run/approved", "sha256:1\n")],
    );
}

/// The change's branch holds its archived change.
fn archived(scratch: &Scratch, root: &Path) {
    on_branch(
        scratch,
        root,
        "osq/001-a",
        &[(
            "repo/openspec/changes/archive/001-a/.run/approved",
            "sha256:2\n",
        )],
    );
}

/// The change's branch holds it only under the rejected directory.
fn rejected(scratch: &Scratch, root: &Path) {
    on_branch(
        scratch,
        root,
        "osq/001-a",
        &[("repo/openspec/changes/rejected/001-a/proposal.md", "no\n")],
    );
}

/// No branch, but the stacked copy holds the approval marker.
fn stacked(scratch: &Scratch, _root: &Path) {
    scratch.write(
        "worktrees/repo/.stacked/001-a/openspec/changes/001-a/.run/approved",
        "sha256:3\n",
    );
}

/// No branch, but the checkout holds the approval marker.
fn checkout(scratch: &Scratch, _root: &Path) {
    scratch.write("repo/openspec/changes/001-a/.run/approved", "sha256:4\n");
}

/// The default branch holds the archive beside an approved branch.
fn landed_beside_branch(scratch: &Scratch, root: &Path) {
    scratch.write(
        "repo/openspec/changes/archive/001-a/proposal.md",
        "archived\n",
    );
    commit(scratch, root, "archive");
    on_branch(
        scratch,
        root,
        "osq/001-a",
        &[("repo/openspec/changes/001-a/.run/approved", "sha256:5\n")],
    );
}

/// Creates branch `osq/001-a` without an `openspec/changes/001-a/` folder.
fn branch_without_change(scratch: &Scratch, root: &Path) {
    on_branch(
        scratch,
        root,
        "osq/001-a",
        &[("repo/openspec/changes/rejected/001-a/proposal.md", "no\n")],
    );
}

/// The stacked copy holds an approval and the branch exists without the change.
fn stacked_branch_without_change(scratch: &Scratch, root: &Path) {
    stacked(scratch, root);
    branch_without_change(scratch, root);
}

/// The stacked copy holds an approval and the branch holds another.
fn stacked_branch_approved(scratch: &Scratch, root: &Path) {
    stacked(scratch, root);
    approved(scratch, root);
}

/// The checkout holds an approval and the branch exists without the change.
fn checkout_branch_without_change(scratch: &Scratch, root: &Path) {
    branch_without_change(scratch, root);
    checkout(scratch, root);
}

/// Proves every row of "Dependency states".
///
/// Covers: rust-vcs/dependency-states
#[test]
fn dependency_states() {
    let rows = [
        Row {
            name: "nothing",
            setup: nothing,
            expected: DependencyState::Unapproved,
        },
        Row {
            name: "landed",
            setup: landed,
            expected: DependencyState::Landed,
        },
        Row {
            name: "approved",
            setup: approved,
            expected: DependencyState::Approved("sha256:1".to_owned()),
        },
        Row {
            name: "archived",
            setup: archived,
            expected: DependencyState::Archived("sha256:2".to_owned()),
        },
        Row {
            name: "rejected",
            setup: rejected,
            expected: DependencyState::Unapproved,
        },
        Row {
            name: "stacked",
            setup: stacked,
            expected: DependencyState::Approved("sha256:3".to_owned()),
        },
        Row {
            name: "checkout",
            setup: checkout,
            expected: DependencyState::Approved("sha256:4".to_owned()),
        },
        Row {
            name: "landed-beside-branch",
            setup: landed_beside_branch,
            expected: DependencyState::Landed,
        },
        Row {
            name: "stacked-branch-without-change",
            setup: stacked_branch_without_change,
            expected: DependencyState::Approved("sha256:3".to_owned()),
        },
        Row {
            name: "stacked-branch-approved",
            setup: stacked_branch_approved,
            expected: DependencyState::Approved("sha256:1".to_owned()),
        },
        Row {
            name: "checkout-branch-without-change",
            setup: checkout_branch_without_change,
            expected: DependencyState::Unapproved,
        },
    ];
    for row in rows {
        let scratch = Scratch::new(&format!("dependency-state-{}", row.name));
        let (root, config, home) = repository(&scratch);
        (row.setup)(&scratch, &root);
        let state = read_dependency_state(&scratch.vcs(&root), &config, &root, &home, FOLDER)
            .expect("read the dependency state");
        assert_eq!(state, row.expected, "for {}", row.name);
    }
}

/// Proves "Dependency state git error": a git error comes back as it is.
///
/// Covers: rust-vcs/dependency-state-git-error
#[test]
fn dependency_state_git_error() {
    let scratch = Scratch::new("dependency-state-git-error");
    let folder = scratch.path().join("not-a-repository");
    fs::create_dir_all(&folder).expect("create the test folder");
    let vcs = GitVcs::new(&folder).with_program("/nonexistent/osq-missing-git");
    let result =
        read_dependency_state(&vcs, &VcsConfig::default(), &folder, scratch.path(), FOLDER);
    assert!(result.is_err(), "a git error must be returned as it is");
}

/// One row of "Stack cut reads".
struct CutRow {
    /// A name for the scratch copy.
    name: &'static str,
    /// The stacked copy's folder name.
    folder: &'static str,
    /// The `.run/stacked-on` text, or none when the copy has no file.
    stacked_on: Option<&'static str>,
    /// The decision the read gives.
    expected: StackCut,
}

/// Proves every row of "Stack cut reads", and a folder without a number.
///
/// Covers: rust-vcs/stack-cut-reads
#[test]
fn stack_cut_reads() {
    let rows = [
        CutRow {
            name: "missing",
            folder: "002-b",
            stacked_on: None,
            expected: StackCut::Wait,
        },
        CutRow {
            name: "declared",
            folder: "002-b",
            stacked_on: Some("001-a sha256:2\n"),
            expected: StackCut::Cut {
                base: "osq/001-a".to_owned(),
            },
        },
        CutRow {
            name: "changed",
            folder: "002-b",
            stacked_on: Some("001-a sha256:9\n"),
            expected: StackCut::Halt {
                reason: RegressionReason::DependencyChanged,
                detail: "001-a was approved again after 002; approve 002 again".to_owned(),
            },
        },
        CutRow {
            name: "empty",
            folder: "002-b",
            stacked_on: Some(""),
            expected: StackCut::Cut {
                base: "main".to_owned(),
            },
        },
        CutRow {
            name: "unnumbered",
            folder: "x-y",
            stacked_on: Some("001-a sha256:9\n"),
            expected: StackCut::Halt {
                reason: RegressionReason::DependencyChanged,
                detail: "001-a was approved again after x-y; approve x-y again".to_owned(),
            },
        },
    ];
    let scratch = Scratch::new("stack-cut-reads");
    let (root, config, home) = repository(&scratch);
    archived(&scratch, &root);
    for row in rows {
        let copy = scratch.path().join("stacked").join(row.folder);
        let stacked_on = copy.join(".run/stacked-on");
        let _ = fs::remove_file(&stacked_on);
        if let Some(text) = row.stacked_on {
            fs::create_dir_all(stacked_on.parent().expect("the marker has a parent"))
                .expect("create the marker folder");
            fs::write(&stacked_on, text).expect("write the marker");
        }
        let cut = read_stack_cut(&scratch.vcs(&root), &config, &root, &home, &copy)
            .expect("read the stack cut");
        assert_eq!(cut, row.expected, "for {}", row.name);
    }
}

/// Proves the archive check the read makes for two archived dependencies.
///
/// Covers: rust-vcs/stack-cut-reads
#[test]
fn stack_cut_archive_checks() {
    let scratch = Scratch::new("stack-cut-archive-checks");
    let (root, config, home) = repository(&scratch);
    archived(&scratch, &root);
    on_branch(
        &scratch,
        &root,
        "osq/002-b",
        &[(
            "repo/openspec/changes/archive/002-b/.run/approved",
            "sha256:2\n",
        )],
    );
    let copy = scratch.path().join("stacked/003-c");
    let stacked_on = copy.join(".run/stacked-on");
    fs::create_dir_all(stacked_on.parent().expect("the marker has a parent"))
        .expect("create the marker folder");
    fs::write(&stacked_on, "001-a sha256:2\n002-b sha256:2\n").expect("write the marker");
    let vcs = scratch.vcs(&root);
    assert_eq!(
        read_dependency_state(&vcs, &config, &root, &home, "001-a").expect("state 001-a"),
        DependencyState::Archived("sha256:2".to_owned()),
    );
    assert_eq!(
        read_dependency_state(&vcs, &config, &root, &home, "002-b").expect("state 002-b"),
        DependencyState::Archived("sha256:2".to_owned()),
    );
    assert_eq!(
        read_stack_cut(&vcs, &config, &root, &home, &copy).expect("read the stack cut"),
        StackCut::Halt {
            reason: RegressionReason::DependencyDiverged,
            detail: "001-a and 002-b archived on separate branches; land one and approve 003 again"
                .to_owned(),
        },
    );
    on_existing_branch(
        &scratch,
        &root,
        "osq/002-b",
        &[(
            "repo/openspec/changes/archive/001-a/proposal.md",
            "archived\n",
        )],
    );
    assert_eq!(
        read_stack_cut(&scratch.vcs(&root), &config, &root, &home, &copy)
            .expect("read the stack cut"),
        StackCut::Cut {
            base: "osq/002-b".to_owned(),
        },
    );
}
