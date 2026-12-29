//! Proves the trial merge reads on scratch repositories and with a fake git.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_vcs::{GitVcs, StatusEntry, TrialMergeForm, Vcs, trial_merge_form};

use support::Scratch;

/// A repository's state that a trial merge must leave alone.
#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    /// HEAD's commit.
    head: String,
    /// The bytes of `.git/index`.
    index: Vec<u8>,
    /// The working tree's status.
    status: Vec<StatusEntry>,
    /// The commit `main` names.
    main: String,
    /// The commit `side` names.
    side: String,
}

/// Adds every file under `repo/` and commits it.
fn commit(scratch: &Scratch, root: &Path, message: &str) {
    let _ = scratch.git(root, &["add", "-A"]);
    let _ = scratch.git(root, &["commit", "-m", message]);
}

/// Creates the repository `repo` with the given files, committed on `main`.
fn repository(scratch: &Scratch, files: &[(&str, &str)]) -> PathBuf {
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
    for (name, text) in files {
        scratch.write(&format!("repo/{name}"), text);
    }
    commit(scratch, &root, "base");
    root
}

/// The state of `root` that a trial merge must not change.
fn snapshot(scratch: &Scratch, root: &Path) -> Snapshot {
    let vcs = scratch.vcs(root);
    Snapshot {
        head: scratch.git(root, &["rev-parse", "HEAD"]).trim().to_owned(),
        index: fs::read(root.join(".git/index")).expect("read the test file"),
        status: vcs.status().expect("read the status"),
        main: scratch.git(root, &["rev-parse", "main"]).trim().to_owned(),
        side: scratch.git(root, &["rev-parse", "side"]).trim().to_owned(),
    }
}

/// Runs one leave-the-repository-alone row.
fn leaves_repository_alone(name: &str, expected: &[&str], build: impl Fn(&Scratch) -> PathBuf) {
    let scratch = Scratch::new(name);
    let root = build(&scratch);
    let vcs = scratch.vcs(&root);
    let before = snapshot(&scratch, &root);
    let paths = vcs
        .trial_merge("main", "side")
        .expect("run the trial merge");
    assert_eq!(paths, expected);
    let after = snapshot(&scratch, &root);
    assert_eq!(after, before);
}

/// The clean row: each side changes a different line of `a.txt`.
fn clean_repository(scratch: &Scratch) -> PathBuf {
    let root = repository(scratch, &[("a.txt", "first\nmiddle\nlast\n")]);
    let _ = scratch.git(&root, &["branch", "side"]);
    scratch.write("repo/a.txt", "MAIN\nmiddle\nlast\n");
    commit(scratch, &root, "main");
    let _ = scratch.git(&root, &["checkout", "side"]);
    scratch.write("repo/a.txt", "first\nmiddle\nSIDE\n");
    commit(scratch, &root, "side");
    let _ = scratch.git(&root, &["checkout", "main"]);
    root
}

/// The conflict row: both sides change the second line and add `added.txt`.
fn conflict_repository(scratch: &Scratch) -> PathBuf {
    let root = repository(scratch, &[("a.txt", "one\nbase\nthree\n")]);
    let _ = scratch.git(&root, &["branch", "side"]);
    scratch.write("repo/a.txt", "one\nmain\nthree\n");
    scratch.write("repo/added.txt", "main\n");
    commit(scratch, &root, "main");
    let _ = scratch.git(&root, &["checkout", "side"]);
    scratch.write("repo/a.txt", "one\nside\nthree\n");
    scratch.write("repo/added.txt", "side\n");
    commit(scratch, &root, "side");
    let _ = scratch.git(&root, &["checkout", "main"]);
    root
}

/// The removal row: `side` removes `keep.txt` while `main` changes it.
fn removal_repository(scratch: &Scratch) -> PathBuf {
    let root = repository(scratch, &[("keep.txt", "base\n")]);
    let _ = scratch.git(&root, &["branch", "side"]);
    scratch.write("repo/keep.txt", "main\n");
    commit(scratch, &root, "main");
    let _ = scratch.git(&root, &["checkout", "side"]);
    fs::remove_file(root.join("keep.txt")).expect("remove the test file");
    commit(scratch, &root, "side");
    let _ = scratch.git(&root, &["checkout", "main"]);
    root
}

/// The unchanged removal row: `side` removes `keep.txt` while `main` changes
/// only `a.txt`.
fn removal_changed_other_repository(scratch: &Scratch) -> PathBuf {
    let root = repository(scratch, &[("a.txt", "a\n"), ("keep.txt", "keep\n")]);
    let _ = scratch.git(&root, &["branch", "side"]);
    scratch.write("repo/a.txt", "main\n");
    commit(scratch, &root, "main");
    let _ = scratch.git(&root, &["checkout", "side"]);
    fs::remove_file(root.join("keep.txt")).expect("remove the test file");
    commit(scratch, &root, "side");
    let _ = scratch.git(&root, &["checkout", "main"]);
    root
}

/// The unchanged removal row the other way: `main` removes `keep.txt` while
/// `side` changes only `a.txt`.
fn removal_changed_ours_repository(scratch: &Scratch) -> PathBuf {
    let root = repository(scratch, &[("a.txt", "a\n"), ("keep.txt", "keep\n")]);
    let _ = scratch.git(&root, &["branch", "side"]);
    fs::remove_file(root.join("keep.txt")).expect("remove the test file");
    commit(scratch, &root, "main");
    let _ = scratch.git(&root, &["checkout", "side"]);
    scratch.write("repo/a.txt", "side\n");
    commit(scratch, &root, "side");
    let _ = scratch.git(&root, &["checkout", "main"]);
    root
}

/// The orphan row: `side` has no commit in common with `main`.
fn orphan_repository(scratch: &Scratch) -> PathBuf {
    let root = repository(scratch, &[("a.txt", "base\n")]);
    let _ = scratch.git(&root, &["checkout", "--orphan", "side"]);
    fs::remove_file(root.join("a.txt")).expect("remove the test file");
    scratch.write("repo/b.txt", "b\n");
    commit(scratch, &root, "orphan side");
    let _ = scratch.git(&root, &["checkout", "main"]);
    root
}

/// Proves every repository row of "Trial merges leave the repository alone".
///
/// Covers: rust-vcs/trial-merges-leave-the-repository-alone
#[test]
fn trial_merges_leave_the_repository_alone() {
    leaves_repository_alone("trial_merge_clean", &[], clean_repository);
    leaves_repository_alone(
        "trial_merge_conflict",
        &["a.txt", "added.txt"],
        conflict_repository,
    );
    leaves_repository_alone("trial_merge_removal", &["keep.txt"], removal_repository);
    leaves_repository_alone(
        "trial_merge_removal_changed_other",
        &[],
        removal_changed_other_repository,
    );
    leaves_repository_alone(
        "trial_merge_removal_changed_ours",
        &[],
        removal_changed_ours_repository,
    );
    leaves_repository_alone("trial_merge_orphan", &[], orphan_repository);
}

/// Proves every version row of "Form by git version".
///
/// Covers: rust-vcs/form-by-git-version
#[test]
fn form_by_git_version() {
    let rows = [
        ("git version 2.34.1", TrialMergeForm::Older),
        ("git version 2.37.9", TrialMergeForm::Older),
        ("git version 2.38.0", TrialMergeForm::WriteTree),
        ("git version 2.43.0.windows.1", TrialMergeForm::WriteTree),
        ("git version 3.0.0", TrialMergeForm::WriteTree),
        ("not git", TrialMergeForm::Older),
        ("git version 1.99.0", TrialMergeForm::Older),
        ("  git version 2.38.0\n", TrialMergeForm::WriteTree),
    ];
    for (text, form) in rows {
        assert_eq!(trial_merge_form(text), form, "{text:?}");
    }
}

/// A fake git for `name`, its recording file and its folder of answers.
fn fake_git(scratch: &Scratch, name: &str) -> (GitVcs, PathBuf, PathBuf) {
    let dir = scratch.path().join(name);
    fs::create_dir_all(&dir).expect("create the test folder");
    let record = dir.join("record");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/trial-git.sh");
    let vcs = GitVcs::new(scratch.path())
        .with_program(fixture.to_string_lossy())
        .with_env("OSQ_FAKE_RECORD", record.to_string_lossy());
    (vcs, record, dir)
}

/// The recorded argument lists, in call order.
fn recorded(record: &Path) -> Vec<String> {
    fs::read_to_string(record)
        .expect("read the test file")
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Proves the write-tree row of "Both forms through a fake git".
///
/// Covers: rust-vcs/both-forms-through-a-fake-git
#[test]
fn both_forms_through_a_fake_git() {
    let scratch = Scratch::new("trial_merge_fake_write_tree");
    let (vcs, record, dir) = fake_git(&scratch, "write-tree");
    fs::write(dir.join("version"), "git version 2.40.0\n").unwrap();
    fs::write(
        dir.join("write-tree-output"),
        b"tree\0src/a.txt\0src/b.txt\0",
    )
    .unwrap();
    fs::write(dir.join("write-tree-exit"), "1\n").unwrap();

    let expected = vec!["src/a.txt".to_owned(), "src/b.txt".to_owned()];
    assert_eq!(vcs.trial_merge("osq/001-a", "main").unwrap(), expected);
    assert_eq!(vcs.trial_merge("osq/001-a", "main").unwrap(), expected);
    let calls = recorded(&record);
    assert_eq!(
        calls.iter().filter(|call| *call == "--version").count(),
        1,
        "{calls:?}"
    );
    let merges: Vec<&String> = calls
        .iter()
        .filter(|call| call.starts_with("merge-tree"))
        .collect();
    assert!(!merges.is_empty(), "{calls:?}");
    for call in merges {
        assert_eq!(
            call,
            "merge-tree --write-tree --name-only --no-messages -z osq/001-a main"
        );
    }
}

/// Proves an unexpected write-tree exit code gives git's output as an error.
///
/// Covers: rust-vcs/both-forms-through-a-fake-git
#[test]
fn unexpected_write_tree_exit_is_an_error() {
    let scratch = Scratch::new("trial_merge_fake_write_tree_error");
    let (vcs, _, dir) = fake_git(&scratch, "write-tree-error");
    fs::write(dir.join("version"), "git version 2.40.0\n").unwrap();
    fs::write(dir.join("write-tree-output"), "boom\n").unwrap();
    fs::write(dir.join("write-tree-exit"), "2\n").unwrap();

    let error = vcs.trial_merge("osq/001-a", "main").unwrap_err();
    let osq_kernel_vcs::VcsError::Failed { command, output } = &error else {
        panic!("expected VcsError::Failed, got {error}");
    };
    assert!(command.contains("merge-tree --write-tree"));
    assert!(output.contains("boom"));
}

/// Proves the older row of "Both forms through a fake git".
///
/// Covers: rust-vcs/both-forms-through-a-fake-git
#[test]
fn older_form_through_a_fake_git() {
    let scratch = Scratch::new("trial_merge_fake_older");
    let (vcs, record, dir) = fake_git(&scratch, "older");
    fs::write(dir.join("version"), "git version 2.34.1\n").unwrap();
    fs::write(dir.join("base"), "base\n").unwrap();
    fs::write(
        dir.join("older-output"),
        "changed in both\n  base 100644 1111 src/a.txt\n  our 100644 1111 src/a.txt\n\
         +<<<<<<< .our\nmerged\n  result 100644 1111 src/b.txt\n",
    )
    .unwrap();

    let expected = vec!["src/a.txt".to_owned()];
    assert_eq!(vcs.trial_merge("osq/001-a", "main").unwrap(), expected);
    assert_eq!(vcs.trial_merge("osq/001-a", "main").unwrap(), expected);
    let calls = recorded(&record);
    assert_eq!(
        calls,
        vec![
            "--version".to_owned(),
            "merge-base --all osq/001-a main".to_owned(),
            "merge-tree base osq/001-a main".to_owned(),
            "merge-base --all osq/001-a main".to_owned(),
            "merge-tree base osq/001-a main".to_owned(),
        ]
    );
}

/// Proves every row of "Removed files in the older form".
///
/// Covers: rust-vcs/removed-files-in-the-older-form
#[test]
fn removed_files_in_the_older_form() {
    let rows = [
        ("removed in remote", "  our    100644 de98 a.txt", &[][..]),
        ("removed in local", "  their  100644 de98 a.txt", &[][..]),
        (
            "removed in remote",
            "  our    100644 a1b0 a.txt",
            &["a.txt"][..],
        ),
        (
            "removed in local",
            "  their  100644 2983 a.txt",
            &["a.txt"][..],
        ),
        (
            "removed in remote",
            "  our    100755 de98 a.txt",
            &["a.txt"][..],
        ),
    ];
    for (index, (header, second, expected)) in rows.into_iter().enumerate() {
        let scratch = Scratch::new(&format!("trial_merge_removed_{index}"));
        let (vcs, _, dir) = fake_git(&scratch, "removed");
        fs::write(dir.join("version"), "git version 2.34.1\n").unwrap();
        fs::write(dir.join("base"), "base\n").unwrap();
        fs::write(
            dir.join("older-output"),
            format!("{header}\n  base   100644 de98 a.txt\n{second}\n"),
        )
        .unwrap();
        let expected: Vec<String> = expected.iter().map(|path| (*path).to_owned()).collect();
        assert_eq!(
            vcs.trial_merge("osq/001-a", "main").unwrap(),
            expected,
            "{header} / {second}"
        );
    }
}

/// The two-base repository of "Trial merge with two bases": `main` and `side`
/// each merge `one` and `two`, then commit the row's changes.
fn two_bases_repository(
    scratch: &Scratch,
    main_change: Option<(&str, &str)>,
    side_changes: &[(&str, &str)],
) -> PathBuf {
    let root = repository(scratch, &[("a.txt", "base\n"), ("b.txt", "base\n")]);
    let _ = scratch.git(&root, &["branch", "one"]);
    let _ = scratch.git(&root, &["branch", "two"]);
    let _ = scratch.git(&root, &["branch", "side"]);
    let _ = scratch.git(&root, &["checkout", "one"]);
    scratch.write("repo/a.txt", "one\n");
    commit(scratch, &root, "one");
    let _ = scratch.git(&root, &["checkout", "two"]);
    scratch.write("repo/b.txt", "two\n");
    commit(scratch, &root, "two");
    let _ = scratch.git(&root, &["checkout", "main"]);
    let _ = scratch.git(&root, &["merge", "--no-ff", "-m", "main merge one", "one"]);
    let _ = scratch.git(&root, &["merge", "--no-ff", "-m", "main merge two", "two"]);
    let _ = scratch.git(&root, &["checkout", "side"]);
    let _ = scratch.git(&root, &["merge", "--no-ff", "-m", "side merge one", "one"]);
    let _ = scratch.git(&root, &["merge", "--no-ff", "-m", "side merge two", "two"]);
    if let Some((name, text)) = main_change {
        let _ = scratch.git(&root, &["checkout", "main"]);
        scratch.write(&format!("repo/{name}"), text);
        commit(scratch, &root, "main change");
    }
    let _ = scratch.git(&root, &["checkout", "side"]);
    for (name, text) in side_changes {
        scratch.write(&format!("repo/{name}"), text);
    }
    commit(scratch, &root, "side change");
    let _ = scratch.git(&root, &["checkout", "main"]);
    root
}

/// Proves every row of "Trial merge with two bases".
///
/// Covers: rust-vcs/trial-merge-with-two-bases
#[test]
fn trial_merge_with_two_bases() {
    leaves_repository_alone("trial_merge_two_bases_compatible", &[], |scratch| {
        two_bases_repository(scratch, None, &[("a.txt", "side\n"), ("b.txt", "side\n")])
    });
    leaves_repository_alone("trial_merge_two_bases_conflict", &["a.txt"], |scratch| {
        two_bases_repository(
            scratch,
            Some(("a.txt", "main\n")),
            &[("a.txt", "side\n"), ("b.txt", "side\n")],
        )
    });
}

/// Proves the older form runs `merge-tree` once for every base, in order.
///
/// Covers: rust-vcs/trial-merge-with-two-bases
#[test]
fn older_form_runs_every_base_through_a_fake_git() {
    let scratch = Scratch::new("trial_merge_fake_two_bases");
    let (vcs, record, dir) = fake_git(&scratch, "two-bases");
    fs::write(dir.join("version"), "git version 2.34.1\n").unwrap();
    fs::write(dir.join("base"), "first\nsecond\n").unwrap();
    fs::write(
        dir.join("older-output"),
        "changed in both\n  base 100644 1111 src/a.txt\n  our 100644 1111 src/a.txt\n\
         +<<<<<<< .our\nmerged\n  result 100644 1111 src/b.txt\n",
    )
    .unwrap();

    assert_eq!(
        vcs.trial_merge("osq/001-a", "main").unwrap(),
        vec!["src/a.txt".to_owned()]
    );
    assert_eq!(
        recorded(&record),
        vec![
            "--version".to_owned(),
            "merge-base --all osq/001-a main".to_owned(),
            "merge-tree first osq/001-a main".to_owned(),
            "merge-tree second osq/001-a main".to_owned(),
        ]
    );
}

/// Proves every row of "Commit of a rev".
///
/// Covers: rust-vcs/commit-of-a-rev
#[test]
fn commit_of_a_rev() {
    let scratch = Scratch::new("trial_merge_commit_of");
    let root = repository(&scratch, &[("a.txt", "a\n")]);
    let main = scratch.git(&root, &["rev-parse", "main"]).trim().to_owned();
    let _ = scratch.git(&root, &["branch", "side"]);
    let _ = scratch.git(&root, &["checkout", "side"]);
    scratch.write("repo/a.txt", "side\n");
    commit(&scratch, &root, "side");
    let side = scratch.git(&root, &["rev-parse", "side"]).trim().to_owned();
    let _ = scratch.git(&root, &["checkout", "main"]);
    let vcs = scratch.vcs(&root);

    assert_eq!(vcs.commit_of("main").unwrap(), Some(main));
    assert_eq!(vcs.commit_of("side").unwrap(), Some(side));
    assert_eq!(vcs.commit_of("missing").unwrap(), None);
}
