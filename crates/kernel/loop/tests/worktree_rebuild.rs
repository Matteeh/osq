//! Proves rebuilding the missing worktrees of approved changes.

mod pass_support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_config::load_config;
use osq_kernel_loop::{WorktreeOutcome, WorktreeRebuild, rebuild_worktrees};
use pass_support::{git, scratch, write_file};

/// The change folder `001-a` and its branch.
const A: &str = "001-a";
/// The change folder `002-b` and its branch.
const B: &str = "002-b";
/// A branch with no worktree and no approved change.
const X: &str = "009-x";
/// A seal core reads.
const SEAL: &str = concat!(
    "sha256:",
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
);

/// What one rebuild's outcome must be.
#[derive(Clone, Copy, Debug)]
enum Expected {
    /// The worktree was rebuilt.
    Rebuilt,
    /// The branch holds no approved change.
    NoSeal,
    /// Rebuilding failed.
    Failed,
}

/// One row of "Missing worktrees are rebuilt".
struct Row {
    /// The row's scratch folder name.
    name: &'static str,
    /// The edit made before the first rebuild.
    edit: fn(&Fixture),
    /// The first run's outcomes, in branch order.
    first: &'static [(&'static str, Expected)],
    /// The second run's outcomes, in branch order.
    second: &'static [(&'static str, Expected)],
}

/// No rebuild is reported.
const NONE: &[(&str, Expected)] = &[];
/// Only `001-a` is rebuilt.
const A_REBUILT: &[(&str, Expected)] = &[(A, Expected::Rebuilt)];
/// Both worktrees are rebuilt.
const BOTH_REBUILT: &[(&str, Expected)] = &[(A, Expected::Rebuilt), (B, Expected::Rebuilt)];
/// `001-a` fails and `002-b` is rebuilt.
const A_FAILED_B_REBUILT: &[(&str, Expected)] = &[(A, Expected::Failed), (B, Expected::Rebuilt)];
/// Only `001-a` has no seal.
const A_NO_SEAL: &[(&str, Expected)] = &[(A, Expected::NoSeal)];
/// Only `009-x` has no seal.
const X_NO_SEAL: &[(&str, Expected)] = &[(X, Expected::NoSeal)];

/// Every row of "Missing worktrees are rebuilt".
const ROWS: &[Row] = &[
    Row {
        name: "none",
        edit: untouched,
        first: NONE,
        second: NONE,
    },
    Row {
        name: "remove-folder-a",
        edit: remove_a,
        first: A_REBUILT,
        second: NONE,
    },
    Row {
        name: "remove-worktree-a",
        edit: remove_worktree_a,
        first: A_REBUILT,
        second: NONE,
    },
    Row {
        name: "remove-both-folders",
        edit: remove_both,
        first: BOTH_REBUILT,
        second: NONE,
    },
    Row {
        name: "remove-both-and-file-a",
        edit: remove_both_and_file_a,
        first: A_FAILED_B_REBUILT,
        second: A_NO_FAILED,
    },
    Row {
        name: "unseal-a",
        edit: unseal_a,
        first: A_NO_SEAL,
        second: A_NO_SEAL,
    },
    Row {
        name: "archive-a",
        edit: archive_a,
        first: A_NO_SEAL,
        second: A_NO_SEAL,
    },
    Row {
        name: "branch-x",
        edit: branch_x,
        first: X_NO_SEAL,
        second: X_NO_SEAL,
    },
];

/// A failed `001-a` is reported again.
const A_NO_FAILED: &[(&str, Expected)] = &[(A, Expected::Failed)];

/// One repository with its change worktrees and a scratch home.
struct Fixture {
    /// The git repository.
    repo: PathBuf,
    /// The folder the worktree root names.
    worktree_root: PathBuf,
    /// The home the stacked root expands.
    home: PathBuf,
    /// The worktree of `001-a`.
    worktree_a: PathBuf,
    /// The worktree of `002-b`.
    worktree_b: PathBuf,
}

/// Builds a repository with a worktree and a sealed commit for `001-a` and `002-b`.
fn build(name: &str) -> Fixture {
    let root = scratch("worktree_rebuild", name);
    let repo = root.join("repo");
    let worktree_root = root.join("worktrees");
    let home = root.join("home");
    fs::create_dir_all(&repo).expect("the repository folder is created");
    fs::create_dir_all(&home).expect("the home folder is created");
    git(&repo, &["init", "-b", "main", "."]);
    write_file(&repo, "README.md", "base\n");
    write_file(&repo, "osq.toml", &config_text(&worktree_root, None, true));
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-m", "base"]);
    let worktree_a = add_worktree(&repo, &worktree_root, A);
    let worktree_b = add_worktree(&repo, &worktree_root, B);
    Fixture {
        repo,
        worktree_root,
        home,
        worktree_a,
        worktree_b,
    }
}

/// Writes `osq.toml` with git on or off, the worktree root and an optional prepare.
fn config_text(worktree_root: &Path, prepare: Option<&str>, enabled: bool) -> String {
    let mut text = format!(
        "[vcs]\nenabled = {enabled}\nauthor = \"Osq Tester <tester@example.com>\"\nworktreeRoot = \"{}\"\n",
        worktree_root.display()
    );
    if let Some(command) = prepare {
        text.push_str("prepare = \"");
        text.push_str(command);
        text.push_str("\"\n");
    }
    text
}

/// Adds the worktree of `folder` and commits its sealed change on its branch.
fn add_worktree(repo: &Path, worktree_root: &Path, folder: &str) -> PathBuf {
    let name = repo
        .file_name()
        .expect("the repository has a folder name")
        .to_string_lossy();
    let path = worktree_root.join(name.as_ref()).join(folder);
    let branch = format!("osq/{folder}");
    let text = path.to_str().expect("the worktree path is UTF-8");
    git(repo, &["worktree", "add", text, "-b", &branch]);
    let change = format!("openspec/changes/{folder}");
    write_file(&path, &format!("{change}/proposal.md"), "proposal\n");
    write_file(
        &path,
        &format!("{change}/.run/approved"),
        &format!("{SEAL}\n"),
    );
    git(&path, &["add", "-A"]);
    git(&path, &["commit", "-m", &format!("approve {folder}")]);
    path
}

/// The edit that changes nothing.
fn untouched(_fixture: &Fixture) {}

/// Removes `001-a`'s worktree folder, leaving its git record.
fn remove_a(fixture: &Fixture) {
    remove_tree(&fixture.worktree_a);
}

/// Removes `001-a`'s worktree with git, so its record goes too.
fn remove_worktree_a(fixture: &Fixture) {
    let path = fixture
        .worktree_a
        .to_str()
        .expect("the worktree path is UTF-8");
    git(&fixture.repo, &["worktree", "remove", "--force", path]);
}

/// Removes both worktree folders.
fn remove_both(fixture: &Fixture) {
    remove_tree(&fixture.worktree_a);
    remove_tree(&fixture.worktree_b);
}

/// Removes both folders and leaves a regular file where `001-a`'s worktree was.
fn remove_both_and_file_a(fixture: &Fixture) {
    remove_both(fixture);
    fs::write(&fixture.worktree_a, "not a folder").expect("the file is written");
}

/// Replaces `001-a`'s seal with a line break and removes its worktree folder.
fn unseal_a(fixture: &Fixture) {
    let change = fixture.worktree_a.join("openspec/changes").join(A);
    write_file(&change, ".run/approved", "\n");
    git(&fixture.worktree_a, &["add", "-A"]);
    git(&fixture.worktree_a, &["commit", "-m", "unseal"]);
    remove_tree(&fixture.worktree_a);
}

/// Moves `001-a`'s change into the archive, commits it and removes its worktree.
fn archive_a(fixture: &Fixture) {
    let changes = fixture.worktree_a.join("openspec/changes");
    let target = changes.join("archive").join(A);
    fs::create_dir_all(target.parent().expect("the archive has a parent"))
        .expect("the archive folder is created");
    fs::rename(changes.join(A), target).expect("the change moves into the archive");
    git(&fixture.worktree_a, &["add", "-A"]);
    git(&fixture.worktree_a, &["commit", "-m", "archive"]);
    remove_tree(&fixture.worktree_a);
}

/// Creates `osq/009-x` at `main`, with no worktree and no approved change.
fn branch_x(fixture: &Fixture) {
    git(&fixture.repo, &["branch", "osq/009-x", "main"]);
}

/// Removes one folder and everything under it.
fn remove_tree(path: &Path) {
    fs::remove_dir_all(path).expect("the worktree folder is removed");
}

/// The paths `git worktree list` names, in its order.
fn worktree_paths(repo: &Path) -> Vec<String> {
    let output = git(repo, &["worktree", "list", "--porcelain"]);
    output
        .lines()
        .filter_map(|line| line.strip_prefix("worktree "))
        .map(str::to_owned)
        .collect()
}

/// Checks one run's outcomes against the row's expected folders and outcomes.
fn check_outcomes(rebuilds: &[WorktreeRebuild], expected: &[(&str, Expected)]) {
    assert_eq!(rebuilds.len(), expected.len(), "rebuilds: {rebuilds:?}");
    for (rebuild, (folder, expected)) in rebuilds.iter().zip(expected) {
        assert_eq!(&rebuild.folder, folder);
        match (expected, &rebuild.outcome) {
            (Expected::Rebuilt, WorktreeOutcome::Rebuilt)
            | (Expected::NoSeal, WorktreeOutcome::NoSeal) => {}
            (Expected::Failed, WorktreeOutcome::Failed(message)) => {
                assert!(
                    !message.is_empty(),
                    "{} failed without a message",
                    rebuild.folder
                );
            }
            (expected, outcome) => {
                panic!("{}: expected {expected:?}, got {outcome:?}", rebuild.folder);
            }
        }
    }
}

/// Checks that each rebuilt worktree is at its old path and holds its change.
fn check_rebuilt(fixture: &Fixture, rebuilds: &[WorktreeRebuild]) {
    let listed = worktree_paths(&fixture.repo);
    for path in &listed {
        let count = listed.iter().filter(|other| *other == path).count();
        assert_eq!(count, 1, "git worktree list names {path} {count} times");
    }
    for rebuild in rebuilds {
        if rebuild.outcome != WorktreeOutcome::Rebuilt {
            continue;
        }
        let old = match rebuild.folder.as_str() {
            A => &fixture.worktree_a,
            B => &fixture.worktree_b,
            other => panic!("unexpected rebuilt folder {other}"),
        };
        assert_eq!(&rebuild.path, old);
        assert!(
            rebuild.path.is_dir(),
            "{} is a folder",
            rebuild.path.display()
        );
        let branch = git(&rebuild.path, &["rev-parse", "--abbrev-ref", "HEAD"]);
        assert_eq!(branch.trim(), format!("osq/{}", rebuild.folder));
        let proposal = rebuild
            .path
            .join(format!("openspec/changes/{}/proposal.md", rebuild.folder));
        assert!(proposal.is_file(), "{} holds its proposal", rebuild.folder);
        assert!(
            listed.contains(&rebuild.path.display().to_string()),
            "git worktree list names {}",
            rebuild.path.display()
        );
    }
}

/// Proves every row of "Missing worktrees are rebuilt".
///
/// Covers: rust-loop/missing-worktrees-are-rebuilt
#[test]
fn missing_worktrees_are_rebuilt() {
    for row in ROWS {
        let fixture = build(row.name);
        (row.edit)(&fixture);
        let config = load_config(&fixture.repo).expect("the config reads");
        let first = rebuild_worktrees(&fixture.repo, &config, &fixture.home)
            .expect("the first rebuild runs");
        check_outcomes(&first, row.first);
        check_rebuilt(&fixture, &first);
        if row.name == "remove-folder-a" {
            let record = fs::read_to_string(fixture.repo.join(".git/osq-trees.jsonl"))
                .expect("the tree record reads");
            assert!(record.contains("\"op\":\"worktree-prune\""), "{record}");
            assert!(record.contains("\"op\":\"worktree-add\""), "{record}");
        }
        let second = rebuild_worktrees(&fixture.repo, &config, &fixture.home)
            .expect("the second rebuild runs");
        check_outcomes(&second, row.second);
    }
}

/// Proves "Rebuild with git off" for a root outside git and an off config.
///
/// Covers: rust-loop/rebuild-with-git-off
#[test]
fn rebuild_with_git_off() {
    let plain = scratch("worktree_rebuild", "git-off-no-repository");
    let worktree_root = plain.join("worktrees");
    write_file(&plain, "osq.toml", &config_text(&worktree_root, None, true));
    let config = load_config(&plain).expect("the config reads");
    let rebuilds = rebuild_worktrees(&plain, &config, &plain).expect("the rebuild runs");
    assert!(rebuilds.is_empty(), "{rebuilds:?}");

    let fixture = build("git-off-repository");
    remove_a(&fixture);
    write_file(
        &fixture.repo,
        "osq.toml",
        &config_text(&fixture.worktree_root, None, false),
    );
    let config = load_config(&fixture.repo).expect("the config reads");
    assert!(!config.vcs.enabled);
    let rebuilds =
        rebuild_worktrees(&fixture.repo, &config, &fixture.home).expect("the rebuild runs");
    assert!(rebuilds.is_empty(), "{rebuilds:?}");
    assert!(!fixture.worktree_a.exists());
}

/// Proves every row of "Prepare runs in a rebuilt worktree".
///
/// Covers: rust-loop/prepare-runs-in-a-rebuilt-worktree
#[test]
fn prepare_runs_in_a_rebuilt_worktree() {
    let rows = [
        ("touch prepared.txt", Expected::Rebuilt),
        ("echo broken; exit 3", Expected::Failed),
    ];
    for (index, (command, expected)) in rows.iter().enumerate() {
        let name = format!("prepare-{index}");
        let fixture = build(&name);
        remove_a(&fixture);
        write_file(
            &fixture.repo,
            "osq.toml",
            &config_text(&fixture.worktree_root, Some(command), true),
        );
        let config = load_config(&fixture.repo).expect("the config reads");
        let rebuilds =
            rebuild_worktrees(&fixture.repo, &config, &fixture.home).expect("the rebuild runs");
        check_outcomes(&rebuilds, &[(A, *expected)]);
        assert!(fixture.worktree_a.is_dir());
        let prepared = fixture.worktree_a.join("prepared.txt").is_file();
        assert_eq!(prepared, matches!(expected, Expected::Rebuilt));
        if let WorktreeOutcome::Failed(message) = &rebuilds[0].outcome {
            assert!(
                message.starts_with("prepare failed in worktree "),
                "{message}"
            );
            assert!(message.contains(" on branch osq/001-a:"), "{message}");
            assert!(message.contains("broken"), "{message}");
        }
    }
}

/// Proves every row of "Rebuild lines".
///
/// Covers: rust-loop/rebuild-lines
#[test]
fn rebuild_lines() {
    let rows = [
        (
            WorktreeOutcome::Rebuilt,
            "recreated worktree /w/001-a for 001-a",
        ),
        (
            WorktreeOutcome::NoSeal,
            "worktree of 001-a not recreated: osq/001-a holds no approved change",
        ),
        (
            WorktreeOutcome::Failed("no".to_owned()),
            "failed to recreate worktree /w/001-a for 001-a: no",
        ),
    ];
    for (outcome, expected) in rows {
        let rebuild = WorktreeRebuild {
            folder: A.to_owned(),
            path: PathBuf::from("/w/001-a"),
            outcome,
        };
        assert_eq!(rebuild.to_string(), expected);
    }
}
