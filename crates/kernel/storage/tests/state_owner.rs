//! Proves one clone on a machine owns the state a database keeps.

mod database_project;

use std::fs;
use std::path::Path;
use std::process::Command;

use database_project::{at_home, move_into_database};
use osq_kernel_storage::{ChangeState, StateRecord, check_state};

/// The change the tests use.
const CHANGE: &str = "openspec/changes/001-one";

/// Names the folder a second process works in.
const CLONE: &str = "STATE_OWNER_CLONE";

/// Makes a clone called `name` with one change and the setting `osq.toml`.
fn clone_of(home: &Path, name: &str, setting: &str) -> std::path::PathBuf {
    let root = home.join(name);
    fs::create_dir_all(root.join(CHANGE)).expect("create the change folder");
    fs::write(root.join("osq.toml"), setting).expect("write the setting");
    root
}

/// The error of a clone that is not the owner.
fn refused(owner: &Path) -> String {
    format!(
        "this project's state belongs to another clone on this machine: {}\nRun osq there. Once that folder is gone, this clone takes over.",
        owner.display()
    )
}

/// The error of the state check at `root`, or nothing.
fn check(root: &Path) -> String {
    check_state(root).map_or_else(|error| error.to_string(), |()| String::new())
}

/// Proves the first clone owns the state, a second one is refused, and a worktree of the owner is the owner.
///
/// Covers: rust-storage/two-clones-of-a-project
#[test]
fn second_clone_is_refused() {
    at_home("second_clone_is_refused", |home| {
        let first = clone_of(home, "first", "");
        move_into_database(home, &first, "shared");
        let setting = fs::read_to_string(first.join("osq.toml")).expect("read the setting");
        let second = clone_of(home, "second", &setting);
        let worktree = clone_of(home, "worktree", "");
        fs::write(
            worktree.join(".git"),
            format!("gitdir: {}/.git/worktrees/worktree\n", first.display()),
        )
        .expect("make a worktree of the first clone");

        assert_eq!(check(&first), "");
        assert_eq!(check(&second), refused(&first));
        let record = StateRecord::Done("1");

        assert_eq!(check(&worktree), "");
        ChangeState::at(&worktree.join(CHANGE))
            .write(record, "worktree")
            .expect("write in the worktree");
        let read = ChangeState::at(&first.join(CHANGE)).read(record);
        assert_eq!(read.as_deref(), Some("worktree"));
        assert_eq!(check(&first.join("../first")), "", "another spelling");
    });
}

/// Proves a clone takes over, in a process of its own, once the folder of the
/// owner is gone, and that it is then the owner.
///
/// Covers: rust-storage/a-clone-that-takes-over
#[test]
fn clone_takes_over() {
    at_home("clone_takes_over", |home| {
        if let Some(clone) = std::env::var_os(CLONE) {
            fs::write(home.join("answer"), check(Path::new(&clone))).expect("write the answer");
            return;
        }
        let first = clone_of(home, "first", "");
        move_into_database(home, &first, "moved");
        assert_eq!(check(&first), "");
        let moved = home.join("moved");
        fs::rename(&first, &moved).expect("move the clone");
        assert_eq!(check(&moved), "", "a clone that was moved goes on");
        fs::create_dir_all(&first).expect("bring the old folder back");
        fs::copy(moved.join("osq.toml"), first.join("osq.toml")).expect("copy the setting");

        let other = Command::new(std::env::current_exe().expect("the test binary has a path"))
            .args(["--exact", "clone_takes_over", "--nocapture"])
            .env(CLONE, &first)
            .output()
            .expect("check the old folder in another process");
        assert!(other.status.success());
        let answer = fs::read_to_string(home.join("answer")).expect("read the answer");
        assert_eq!(answer, refused(&moved));
    });
}
