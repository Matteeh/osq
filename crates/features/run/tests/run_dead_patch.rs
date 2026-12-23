//! Proves a retry after a scope or test gate death starts from the dead patch.

mod support;
mod worktree_support;

use std::fs;
use std::path::PathBuf;

use osq_feature_run::{PriorAttempt, RestoredWork, executor_prompt, executor_prompt_restored};
use osq_kernel_storage::read_retry_context;

use support::{FOLDER, TASK};
use worktree_support::Repo;

/// The change folder's path in the worktree.
const CHANGE: &str = "openspec/changes/001-a";

/// The dead patch's path relative to the tree's root.
const PATCH: &str = "openspec/changes/001-a/.run/dead/1.patch";

/// The files a row's first attempt writes.
#[derive(Clone, Copy)]
enum FirstFiles {
    /// `src/a.txt` and `other.txt`.
    Outside,
    /// `src/a.txt` and a changed `src/tests/old.rs`.
    Frozen,
}

/// One row of "Retry from the dead patch".
struct Row {
    /// The scratch folder's suffix and the assertion's label.
    name: &'static str,
    /// The value of `[retry]` `fromDeadPatch`.
    from_dead_patch: bool,
    /// The files the first attempt writes.
    files: FirstFiles,
    /// The first run's death reason.
    death: &'static str,
    /// The retry event's reason.
    retry_reason: &'static str,
    /// Whether the retry ends done.
    done: bool,
    /// Whether the retry restores the patch and uses the restored prompt.
    restored: bool,
    /// The left-out paths the restored prompt names.
    left_out: &'static [&'static str],
}

/// Every "Retry from the dead patch" row, in the table's order.
const ROWS: &[Row] = &[
    Row {
        name: "scope-enabled",
        from_dead_patch: true,
        files: FirstFiles::Outside,
        death: "scope_violation",
        retry_reason: "scope_violation",
        done: true,
        restored: true,
        left_out: &["other.txt"],
    },
    Row {
        name: "test-enabled",
        from_dead_patch: true,
        files: FirstFiles::Frozen,
        death: "undeclared_test_change",
        retry_reason: "undeclared_test_change",
        done: true,
        restored: true,
        left_out: &["src/tests/old.rs"],
    },
    Row {
        name: "scope-disabled",
        from_dead_patch: false,
        files: FirstFiles::Outside,
        death: "scope_violation",
        retry_reason: "scope_violation",
        done: false,
        restored: false,
        left_out: &[],
    },
    Row {
        name: "reason-ineligible",
        from_dead_patch: true,
        files: FirstFiles::Outside,
        death: "scope_violation",
        retry_reason: "verify_red",
        done: false,
        restored: false,
        left_out: &[],
    },
];

/// The fake pi's executable path, made absolute for `pi.bin`.
fn patch_pi() -> String {
    support::fixture("patch-pi")
        .join("run.sh")
        .to_string_lossy()
        .into_owned()
}

/// Builds the checkout's config with git on and `fromDeadPatch` as given.
fn config(from_dead_patch: bool) -> String {
    format!(
        "[executor]\nharness = \"pi\"\nmodel = \"test-model\"\n\n[pi]\nbin = \"{}\"\n\n[vcs]\nenabled = true\nauthor = \"Osq Bot <bot@example.com>\"\n\n[retry]\nfromDeadPatch = {from_dead_patch}\n",
        patch_pi()
    )
}

/// The file the fake pi saves beside the worktree with `suffix`.
fn saved_beside(repo: &Repo, suffix: &str) -> PathBuf {
    let parent = repo.worktree.parent().expect("the worktree has a parent");
    let name = repo
        .worktree
        .file_name()
        .expect("the worktree has a name")
        .to_string_lossy();
    parent.join(format!("{name}.{suffix}"))
}

/// Appends the retry event for attempt 2 and moves the dead marker aside.
fn retry_by_hand(repo: &Repo, reason: &str) {
    let relative = format!("{CHANGE}/.run/events/{TASK}.jsonl");
    let mut events = support::read_text(&repo.worktree, &relative);
    if !events.ends_with('\n') {
        events.push('\n');
    }
    let line = format!(
        "{{\"timestamp\":\"2026-01-01T00:00:00.000Z\",\"type\":\"retry\",\"data\":{{\"target\":\"{TASK}\",\"reason\":\"{reason}\",\"attempt\":2}}}}\n"
    );
    events.push_str(&line);
    support::write(&repo.worktree, &relative, events);
    let change = repo.worktree.join(CHANGE);
    fs::rename(
        change.join(".run/dead/1.md"),
        change.join(".run/dead/1.1.md"),
    )
    .expect("the dead marker moves aside");
}

/// The prior attempt the retry's events and retained marker give.
fn prior(repo: &Repo) -> PriorAttempt {
    let context = read_retry_context(&repo.worktree.join(CHANGE), TASK);
    assert_eq!(context.attempt, 2, "the retry context's attempt");
    PriorAttempt {
        attempt: u32::try_from(context.attempt).expect("the attempt fits u32"),
        reason: context.reason,
        output: context.output,
    }
}

/// The expected prompt for a row's second attempt.
fn expected_prompt(repo: &Repo, row: &Row) -> String {
    let change = repo.worktree.join(CHANGE);
    let prior = prior(repo);
    if row.restored {
        let restored = RestoredWork {
            patch: PATCH.to_owned(),
            left_out: row.left_out.iter().map(|path| (*path).to_owned()).collect(),
        };
        executor_prompt_restored(&repo.worktree, &change, TASK, &prior, &restored)
            .expect("the restored prompt builds")
    } else {
        executor_prompt(&repo.worktree, &change, TASK, &prior).expect("the usual prompt builds")
    }
}

/// Asserts the row's second attempt stores its files and ends as the row says.
fn check_second(repo: &Repo, row: &Row, second: Result<osq_core::Output, osq_core::FeatureError>) {
    let saved =
        fs::read_to_string(saved_beside(repo, "prompt")).expect("the fake pi saved its prompt");
    assert_eq!(
        saved,
        expected_prompt(repo, row),
        "{}: the prompt",
        row.name
    );
    let exists = fs::read_to_string(saved_beside(repo, "a"))
        .expect("the fake pi noted whether src/a.txt exists");
    if row.done {
        let output = second.expect("the retry is done");
        assert_eq!(
            output.text,
            format!("Task {TASK} of {FOLDER} done\n"),
            "{}: the ending",
            row.name
        );
        assert_eq!(
            exists, "exists\n",
            "{}: src/a.txt exists when pi starts",
            row.name
        );
    } else {
        let error = second.expect_err("the retry dies as verify_red");
        assert_eq!(
            error.to_string(),
            "run failed: task 1 of 001-a died: verify_red",
            "{}: the ending",
            row.name
        );
        assert_eq!(
            exists, "missing\n",
            "{}: src/a.txt is absent when pi starts",
            row.name
        );
    }
}

/// Proves every row of "Retry from the dead patch".
///
/// Covers: rust-run/retry-from-the-dead-patch
#[test]
fn retry_from_the_dead_patch() {
    for row in ROWS {
        let repo = worktree_support::build(&format!("dead-patch-{}", row.name));
        support::write(&repo.checkout, "osq.toml", config(row.from_dead_patch));
        let mode = match row.files {
            FirstFiles::Outside => "outside",
            FirstFiles::Frozen => "frozen",
        };
        worktree_support::mode(&repo, mode);
        let first = worktree_support::run(&repo, &[FOLDER, TASK]).expect_err("the first run dies");
        assert_eq!(
            first.to_string(),
            format!("run failed: task 1 of 001-a died: {}", row.death),
            "{}: the first death",
            row.name
        );
        retry_by_hand(&repo, row.retry_reason);
        let second = worktree_support::run(&repo, &[FOLDER, TASK]);
        check_second(&repo, row, second);
        match row.name {
            "scope-enabled" => {
                assert!(
                    !repo.worktree.join("other.txt").exists(),
                    "the left-out file is discarded"
                );
                let tip = worktree_support::tip(&repo.checkout, "osq/001-a");
                assert!(
                    worktree_support::name_status(&repo.worktree, &tip).contains("A\tsrc/a.txt\n"),
                    "the done commit holds src/a.txt"
                );
            }
            "test-enabled" => {
                let committed =
                    support::read_text(&support::fixture("run-project"), "src/tests/old.rs");
                assert_eq!(
                    support::read_text(&repo.worktree, "src/tests/old.rs"),
                    committed,
                    "the left-out test is as committed"
                );
            }
            _ => {}
        }
    }
}

/// Proves "Dead patch that no longer fits".
///
/// Covers: rust-run/dead-patch-that-no-longer-fits
#[test]
fn dead_patch_that_no_longer_fits() {
    let repo = worktree_support::build("dead-patch-fits");
    support::write(&repo.checkout, "osq.toml", config(true));
    worktree_support::mode(&repo, "outside");
    let first = worktree_support::run(&repo, &[FOLDER, TASK]).expect_err("the first run dies");
    assert_eq!(
        first.to_string(),
        "run failed: task 1 of 001-a died: scope_violation",
        "the first death"
    );
    retry_by_hand(&repo, "scope_violation");
    support::write(&repo.worktree, "src/a.txt", "z\n");
    worktree_support::git(&repo.worktree, &["add", "src/a.txt"]);
    worktree_support::git(&repo.worktree, &["commit", "-q", "-m", "z"]);
    let change = repo.worktree.join(CHANGE);
    let prior = prior(&repo);
    let expected =
        executor_prompt(&repo.worktree, &change, TASK, &prior).expect("the usual prompt builds");
    let output = worktree_support::run(&repo, &[FOLDER, TASK]).expect("the retry is done");
    assert_eq!(output.text, "Task 1 of 001-a done\n", "the ending");
    assert_eq!(
        support::read_text(&repo.worktree, "src/a.txt"),
        "z\n",
        "src/a.txt keeps its committed content"
    );
    let exists = fs::read_to_string(saved_beside(&repo, "a"))
        .expect("the fake pi noted whether src/a.txt exists");
    assert_eq!(exists, "exists\n", "src/a.txt exists when pi starts");
    let saved =
        fs::read_to_string(saved_beside(&repo, "prompt")).expect("the fake pi saved its prompt");
    assert_eq!(saved, expected, "the prompt is the usual one");
}
