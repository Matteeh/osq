//! Proves git holds no state of a project whose database keeps it.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_kernel_storage::import_state;
use osq_kernel_vcs::{GitVcs, Vcs};
use support::Scratch;

/// The approval of the change every test uses.
const APPROVED: &str = "openspec/changes/001-one/.run/approved";
/// A plan file of that change.
const PLAN: &str = "openspec/changes/001-one/proposal.md";
/// The author of a commit.
const AUTHOR: &str = "osq <osq@noreply.invalid>";

/// Runs `body` in a process of its own whose home folder is new and empty,
/// because a project's database lies under the home folder.
fn at_home(test: &str, body: impl FnOnce(&Path)) {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("state_outside_git_homes")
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

/// A repository with one change that is approved, its state in a database when
/// `home` is given.
fn repository(name: &str, home: Option<&Path>) -> (Scratch, PathBuf) {
    let scratch = Scratch::new(name);
    let root = scratch.path().join("repo");
    scratch.write(&format!("repo/{PLAN}"), "# One\n");
    scratch.write(&format!("repo/{APPROVED}"), "hash\n");
    let _ = scratch.git(&root, &["init", "-q", "-b", "main"]);
    let _ = scratch.git(&root, &["config", "user.name", "Test"]);
    let _ = scratch.git(&root, &["config", "user.email", "test@example.com"]);
    if let Some(home) = home {
        import_state(&root, &home.join(".osq/projects/git/osq.db")).expect("import the state");
        fs::remove_file(root.join(APPROVED)).expect("remove the state file");
        scratch.write("repo/osq.toml", "[state]\ndatabase = \"git\"\n");
    }
    let _ = scratch.git(&root, &["add", "-A"]);
    let _ = scratch.git(&root, &["commit", "-q", "-m", "start"]);
    (scratch, root)
}

/// The commit that committing `paths` gives.
fn made(vcs: &GitVcs, paths: &[&str]) -> String {
    vcs.commit(paths, "a commit", AUTHOR).expect("commit")
}

/// The text of `path` at `rev`.
fn shown(vcs: &GitVcs, rev: &str, path: &str) -> Option<String> {
    vcs.show(rev, path).expect("read the path")
}

/// Proves what a commit of plan files, records or both holds.
///
/// Covers: rust-vcs/a-commit-without-state
#[test]
fn a_commit_without_state() {
    at_home("a_commit_without_state", |home| {
        let (scratch, root) = repository("commit_without_state", Some(home));
        let vcs = scratch.vcs(&root);
        let head = || scratch.git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
        let files = || scratch.git(&root, &["show", "--format=", "--name-only", "HEAD"]);
        let start = head();
        assert_eq!(made(&vcs, &[APPROVED]), start);
        assert_eq!(made(&vcs, &[PLAN]), start);
        assert_eq!(made(&vcs, &[]), start);
        assert_eq!(head(), start, "none makes a commit");

        scratch.write(&format!("repo/{PLAN}"), "# One, better\n");
        let made = vcs
            .commit(&[PLAN, APPROVED], "a plan and a record", AUTHOR)
            .expect("the plan is committed");
        assert_eq!(made, head());
        assert_ne!(made, start);
        assert_eq!(files().trim(), PLAN);

        scratch.write("repo/new.txt", "new\n");
        vcs.stage(&[APPROVED]).expect("nothing to stage");
        vcs.stage(&["new.txt", APPROVED]).expect("stage the file");
        let staged = vcs
            .commit(&[], "what is staged", AUTHOR)
            .expect("the file is committed");
        assert_eq!(staged, head());
        assert_eq!(files().trim(), "new.txt");
    });
}

/// Proves a merge that brings no file still gets its commit.
///
/// Covers: rust-vcs/a-merge-without-files
#[test]
fn a_merge_without_files() {
    at_home("a_merge_without_files", |home| {
        let (scratch, root) = repository("merge_without_files", Some(home));
        let vcs = scratch.vcs(&root);
        let _ = scratch.git(&root, &["checkout", "-q", "-b", "other"]);
        let _ = scratch.git(&root, &["commit", "-q", "--allow-empty", "-m", "empty"]);
        let _ = scratch.git(&root, &["checkout", "-q", "main"]);
        let _ = scratch.git(&root, &["merge", "-q", "--no-ff", "--no-commit", "other"]);
        let merged = vcs
            .commit(&[], "the merge", AUTHOR)
            .expect("the merge is committed");
        let parents = scratch.git(&root, &["show", "-s", "--format=%P", &merged]);
        assert_eq!(parents.split_whitespace().count(), 2);
    });
}

/// Proves a record read at a commit comes from the database.
///
/// Covers: rust-vcs/a-record-at-a-commit
#[test]
fn a_record_at_a_commit() {
    at_home("a_record_at_a_commit", |home| {
        let (scratch, root) = repository("record_at_a_commit", Some(home));
        let vcs = scratch.vcs(&root);
        assert_eq!(shown(&vcs, "main", APPROVED), Some(String::from("hash\n")));
        assert_eq!(shown(&vcs, "main", PLAN), Some(String::from("# One\n")));
        let base = "openspec/changes/001-one/.run/base";
        assert_eq!(
            shown(&vcs, "main", base),
            None,
            "a record that is not there"
        );
        let _ = scratch.git(&root, &["checkout", "-q", "--orphan", "empty"]);
        let _ = scratch.git(&root, &["rm", "-rq", "--cached", "."]);
        let _ = scratch.git(&root, &["commit", "-q", "--allow-empty", "-m", "empty"]);
        assert_eq!(
            shown(&vcs, "empty", APPROVED),
            None,
            "a commit without the change"
        );

        let (scratch, root) = repository("record_in_git", None);
        let vcs = scratch.vcs(&root);
        fs::write(root.join(APPROVED), "other\n").expect("write another approval");
        assert_eq!(shown(&vcs, "main", APPROVED), Some(String::from("hash\n")));
        let made = vcs
            .commit(&[APPROVED], "a record", AUTHOR)
            .expect("files commit their records");
        assert_eq!(
            scratch
                .git(&root, &["show", "--format=", "--name-only", &made])
                .trim(),
            APPROVED
        );
        assert!(vcs.commit(&[APPROVED], "again", AUTHOR).is_err());
    });
}
