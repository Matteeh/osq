//! Proves approvals of a project whose state is in a database, stacked ones
//! included.

mod worktree_support;

use std::fs;
use std::path::Path;
use std::process::Command;

use osq_kernel_storage::{ChangeState, StateRecord, import_state};
use worktree_support::{Repo, approve, build, git};

/// The change that is approved first.
const FIRST: &str = "001-alpha-twice";
/// The change that waits for the first.
const SECOND: &str = "002-gamma";

/// Runs `body` in a process of its own whose home folder is new and empty,
/// because a project's database lies under the home folder.
fn at_home(test: &str, body: impl FnOnce(&Path)) {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("approve_on_database")
        .join(test);
    if std::env::var_os("HOME").as_deref() == Some(home.as_os_str()) {
        return body(&home);
    }
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).expect("create the home folder");
    let run = Command::new(std::env::current_exe().expect("the test binary has a path"))
        .args(["--exact", test, "--nocapture"])
        .env("HOME", &home)
        .output()
        .expect("run the test in its own home");
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

/// Approves the first change and then the one that waits for it, and gives
/// what osq said without the repository's own path.
fn approve_both(repo: &Repo) -> String {
    let path = repo.path.join("openspec/changes/002-gamma/proposal.md");
    let text = fs::read_to_string(&path).expect("read the proposal");
    let text = text.replace("depends_on: []", "depends_on: [\"001\"]");
    fs::write(path, text).expect("write the proposal");
    git(
        &repo.path,
        &["rm", "-rq", "openspec/changes/002-gamma/.run"],
    );
    git(&repo.path, &["commit", "-qam", "start without an approval"]);
    ["1", "2"]
        .map(|change| approve(&repo.path, &[change]).expect("approve").text)
        .concat()
        .replace(&repo.root.display().to_string(), "")
}

/// Proves both approvals say the same as with files, and are in the database.
///
/// Covers: rust-approve/a-stacked-approval-on-a-database
#[test]
fn stacked_on_a_database() {
    at_home("stacked_on_a_database", |home| {
        let on_files = approve_both(&build("stacked_on_files", &[]));
        let repo = build(
            "stacked_on_a_database",
            &["\n[state]", "database = \"approve\""],
        );
        import_state(&repo.path, &home.join(".osq/projects/approve/osq.db"))
            .expect("make the database");
        assert_eq!(approve_both(&repo), on_files);

        let stacked = repo.root.join("worktrees/repo/.stacked").join(SECOND);
        for (tree, folder) in [
            (repo.worktree_folder(FIRST), FIRST),
            (stacked.join("openspec/changes").join(SECOND), SECOND),
        ] {
            let state = ChangeState::at(&tree);
            assert!(state.has(StateRecord::Approval), "{folder} is approved");
            assert!(!tree.join(".run/approved").exists(), "{folder} has no file");
        }
        let files = git(
            &repo.path,
            &["ls-tree", "-r", "--name-only", "osq/001-alpha-twice"],
        );
        assert!(files.contains("changes/001-alpha-twice/proposal.md"));
        assert!(!files.contains("/.run/"), "{files}");
    });
}
