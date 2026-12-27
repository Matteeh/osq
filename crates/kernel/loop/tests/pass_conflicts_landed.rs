//! Proves the loop's trial merge does not report a conflict for a change whose
//! landed base the default branch already holds.

mod pass_support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::{Envelope, Event};
use osq_core::parse_event_line;
use osq_kernel_config::Config;
use osq_kernel_loop::{Conflict, PassChange, find_conflicts, pass_changes};
use osq_kernel_storage::timestamp_ms;
use pass_support::{
    change_events, git, osq_worktree, read_change_events, repository, running_change, scratch,
    write_file,
};

/// One built landed-base case: its root, its running changes and their folders.
struct Case {
    /// The project root.
    root: PathBuf,
    /// Every running change the pass reads.
    changes: Vec<PassChange>,
    /// The running changes' folders.
    folders: Vec<PathBuf>,
}

/// The default config with git on.
fn git_on() -> Config {
    let mut config = Config::default();
    config.vcs.enabled = true;
    config
}

/// The fixed time the conflict lines carry.
fn now() -> i64 {
    timestamp_ms("2026-11-04T10:00:00.000Z").expect("the test time is fixed-form")
}

/// Writes one file and commits it in a tree.
fn commit_file(tree: &Path, relative: &str, text: &str) {
    write_file(tree, relative, text);
    git(tree, &["add", relative]);
    git(tree, &["commit", "-m", "change"]);
}

/// Creates the branch `osq/001-a` with its one commit and gives its tip.
fn commit_landed_base(root: &Path) -> String {
    let name = root
        .file_name()
        .expect("the scratch root has a name")
        .to_string_lossy()
        .into_owned();
    let path = root
        .parent()
        .expect("the scratch root has a parent")
        .join(format!("{name}-001-a-branch"));
    let _ = fs::remove_dir_all(&path);
    let text = path.to_str().expect("the branch path is UTF-8");
    git(root, &["worktree", "add", text, "-b", "osq/001-a"]);
    write_file(&path, "src/a.txt", "one\n");
    git(&path, &["add", "src/a.txt"]);
    git(&path, &["commit", "-m", "change one"]);
    let tip = git(&path, &["rev-parse", "HEAD"]).trim().to_owned();
    git(root, &["worktree", "remove", text]);
    tip
}

/// Builds the landed-base repository before the row's addition.
fn build(row: &str) -> Case {
    let root = scratch("pass_conflicts_landed", row);
    repository(&root, &[("src/a.txt", "base\n")]);
    let one_tip = commit_landed_base(&root);
    running_change(&root, "002-b", 2);
    let second_tree = osq_worktree(&root, "002-b");
    git(&second_tree, &["merge", "--ff-only", "osq/001-a"]);
    commit_file(&second_tree, "src/a.txt", "two\n");
    write_file(&root, "src/a.txt", "one\n");
    git(&root, &["add", "src/a.txt"]);
    let message = format!("osq: 001 squash\n\nOsq-Change: 001-a\nOsq-Head: {one_tip}");
    git(&root, &["commit", "-m", &message]);
    let mut folders = vec![second_tree.join("openspec/changes/002-b")];
    match row {
        "nothing" => {}
        "main-edit" => commit_file(&root, "src/a.txt", "main\n"),
        "third-change" => {
            running_change(&root, "003-c", 2);
            let third_tree = osq_worktree(&root, "003-c");
            commit_file(&third_tree, "src/c.txt", "c\n");
            folders.push(third_tree.join("openspec/changes/003-c"));
        }
        _ => panic!("the row names a landed-base case"),
    }
    let changes = pass_changes(&root, &git_on())
        .expect("the worktree changes read")
        .changes;
    Case {
        root,
        changes,
        folders,
    }
}

/// The conflicts each row expects.
fn expected(row: &str) -> Vec<Conflict> {
    match row {
        "nothing" | "third-change" => Vec::new(),
        "main-edit" => vec![Conflict {
            folder: "002-b".to_owned(),
            against: "main".to_owned(),
            paths: vec!["src/a.txt".to_owned()],
        }],
        _ => panic!("the row names a landed-base case"),
    }
}

/// A repository's HEAD, index, status, branch tips and every worktree's state.
fn state(root: &Path) -> Vec<String> {
    let mut lines = vec![
        git(root, &["rev-parse", "HEAD"]),
        git(root, &["ls-files", "-s"]),
        git(root, &["status", "--porcelain"]),
        git(
            root,
            &[
                "for-each-ref",
                "--format=%(refname) %(objectname)",
                "refs/heads",
            ],
        ),
    ];
    for line in git(root, &["worktree", "list", "--porcelain"]).lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            let tree = Path::new(path);
            lines.push(git(tree, &["rev-parse", "HEAD"]));
            lines.push(git(tree, &["ls-files", "-s"]));
            lines.push(git(tree, &["status", "--porcelain"]));
        }
    }
    lines
}

/// One change's conflict lines, with their timestamps.
fn conflict_lines(change: &Path) -> Vec<(String, String, Vec<String>)> {
    read_change_events(change)
        .lines()
        .filter_map(|line| match parse_event_line(line) {
            Ok(Envelope {
                timestamp,
                event: Event::ConflictFound(data),
            }) => Some((timestamp, data.against, data.paths)),
            _ => None,
        })
        .collect()
}

/// Proves every row of "Landed base is no conflict".
///
/// Covers: rust-loop/landed-base-is-no-conflict
#[test]
fn landed_base_is_no_conflict() {
    for row in ["nothing", "main-edit", "third-change"] {
        let case = build(row);
        let before = state(&case.root);
        let conflicts = find_conflicts(&case.root, &git_on(), &case.changes, now())
            .expect("the trial merges run");
        assert_eq!(conflicts, expected(row), "{row}");
        assert_eq!(state(&case.root), before, "{row}");
        let found = expected(row);
        for folder in &case.folders {
            let name = folder
                .file_name()
                .expect("the change folder has a name")
                .to_string_lossy();
            let lines = conflict_lines(folder);
            if let Some(conflict) = found.iter().find(|conflict| conflict.folder == name) {
                assert_eq!(
                    lines,
                    vec![(
                        "2026-11-04T10:00:00.000Z".to_owned(),
                        conflict.against.clone(),
                        conflict.paths.clone(),
                    )],
                    "{row}"
                );
            } else {
                assert!(lines.is_empty(), "{row}");
                assert!(!change_events(folder).exists(), "{row}");
            }
        }
    }
}
