//! Proves cutting a stacked approval into its branch and worktree.

mod worktree_support;

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::{Event, RegressionReason};
use osq_core::{FeatureError, Output, parse_event_line};

use worktree_support::{Repo, approve, branches, build, git};

/// The change every cut test stacks on.
const ALPHA: &str = "001-alpha-twice";
/// The dependency's branch.
const ALPHA_BRANCH: &str = "osq/001-alpha-twice";
/// The stacked change every cut test cuts.
const GAMMA: &str = "002-gamma";
/// The stacked change's branch.
const GAMMA_BRANCH: &str = "osq/002-gamma";

/// Proves each row of "Cut argument errors".
///
/// Covers: rust-approve/cut-argument-errors
#[test]
fn cut_argument_errors() {
    let root = empty_root("cut_argument_errors");
    let cases: [(&[&str], &str); 2] = [
        (
            &["--cut"],
            "usage of approve: expected one change id, got 0",
        ),
        (
            &["1", "--cut", "2"],
            "usage of approve: expected one change id, got 2",
        ),
    ];
    for (args, expected) in cases {
        let error = approve(&root, args).expect_err("the invocation is refused");
        assert_eq!(error.to_string(), expected, "{args:?}");
    }
}

/// Proves "Cut with git off".
///
/// Covers: rust-approve/cut-with-git-off
#[test]
fn cut_with_git_off() {
    let root = worktree_support::scratch_copy("cut_with_git_off");
    let error = cut(&root, "2").expect_err("a cut needs git");
    assert_eq!(
        error.to_string(),
        "approve failed: stacked approvals need vcs.enabled"
    );
}

/// Proves "Cut onto an archived dependency".
///
/// Covers: rust-approve/cut-onto-an-archived-dependency
#[test]
fn cut_onto_an_archived_dependency() {
    let repo = archived_repo("cut_onto_an_archived_dependency");
    let copy = stacked_copy(&repo, GAMMA);
    let approved = fs::read_to_string(copy.join(".run/approved")).expect("the stack's seal reads");
    let base = git(&repo.path, &["rev-parse", ALPHA_BRANCH])
        .trim()
        .to_owned();
    let output = cut(&repo.path, "2").expect("the cut gives an Output");
    assert_eq!(
        output.text,
        format!(
            "stacked {GAMMA} on {ALPHA_BRANCH}: worktree {}\n",
            worktree(&repo, GAMMA).display()
        )
    );
    let commit = first_commit(&repo.path, ALPHA_BRANCH, GAMMA_BRANCH);
    assert_eq!(subject(&repo.path, &commit), "osq: 002 approved");
    assert_eq!(parent(&repo.path, &commit), base);
    assert_eq!(
        fs::read_to_string(
            worktree(&repo, GAMMA)
                .join("openspec/changes")
                .join(GAMMA)
                .join(".run/base")
        )
        .expect("the base reads"),
        format!("{base}\n")
    );
    assert_eq!(
        fs::read_to_string(copied(&repo, GAMMA).join(".run/approved"))
            .expect("the copy's seal reads"),
        approved
    );
    assert!(
        !repo
            .root
            .join("worktrees/repo/.stacked")
            .join(GAMMA)
            .exists()
    );
}

/// Proves every row of "Cut decisions on disk".
///
/// Covers: rust-approve/cut-decisions-on-disk
#[test]
fn cut_decisions_on_disk() {
    check_wait_row("cut_decisions_wait", |_| {});
    check_wait_row("cut_decisions_no_file", |repo| {
        fs::remove_file(stacked_copy(repo, GAMMA).join(".run/stacked-on"))
            .expect("the stacked-on file is removed");
    });
    check_main_row("cut_decisions_main");
    check_rejected_row("cut_decisions_rejected");
    check_halted_row("cut_decisions_halted");
}

/// Proves "Cut fails and resumes".
///
/// Covers: rust-approve/cut-fails-and-resumes
#[test]
fn cut_fails_and_resumes() {
    let repo = archived_repo("cut_fails_and_resumes");
    append_prepare(&repo.path, "exit 3");
    let error = cut(&repo.path, "2").expect_err("the prepare halts the cut");
    assert_eq!(
        error.to_string(),
        "approve failed: spec 002 halted (stack_cut_failed)"
    );
    assert!(branches(&repo.path).contains(&GAMMA_BRANCH.to_owned()));
    assert!(worktree(&repo, GAMMA).is_dir());
    assert!(
        repo.root
            .join("worktrees/repo/.stacked")
            .join(GAMMA)
            .is_dir()
    );
    let copy = stacked_copy(&repo, GAMMA);
    assert_eq!(
        last_regression(&copy),
        Some(RegressionReason::StackCutFailed)
    );

    write_config(&repo, "true");
    fs::remove_file(copy.join(".run/regressed/change.md")).expect("the halt is removed");
    cut(&repo.path, "2").expect("the second cut succeeds");
    assert_eq!(
        git(
            &repo.path,
            &[
                "rev-list",
                "--count",
                &format!("{ALPHA_BRANCH}..{GAMMA_BRANCH}")
            ]
        )
        .trim(),
        "1",
        "one approved commit"
    );
    assert_eq!(
        subject(&repo.path, GAMMA_BRANCH),
        "osq: 002 approved",
        "the only commit is the approval"
    );
    assert!(
        !repo
            .root
            .join("worktrees/repo/.stacked")
            .join(GAMMA)
            .exists()
    );
}

/// Proves "Approving a halted waiting change again".
///
/// Covers: rust-approve/approving-a-halted-waiting-change-again
#[test]
fn approving_a_halted_waiting_change_again() {
    let repo = archived_repo("approving_a_halted_waiting_change_again");
    let copy = stacked_copy(&repo, GAMMA);
    let approved = fs::read(copy.join(".run/approved")).expect("the stack's seal reads");
    let error = approve(&repo.path, &["2"]).expect_err("the stacked copy is not active");
    assert_eq!(
        error.to_string(),
        "approve failed: no change matches \"2\"; give the change's number, such as 7 or 007, or its full folder name"
    );
    assert_eq!(
        fs::read(copy.join(".run/approved")).expect("the seal reads"),
        approved,
        "the first run changes nothing"
    );
    assert!(!repo.path.join("openspec/changes").join(GAMMA).exists());
    write_halt(&copy);
    git(&repo.path, &["branch", "osq/002-gamma-old"]);
    let refused = approve(&repo.path, &["gamma"]).expect_err("a slug names no stacked copy");
    assert_eq!(
        refused.to_string(),
        "approve failed: no change matches \"gamma\"; give the change's number, such as 7 or 007, or its full folder name"
    );
    approve(&repo.path, &["2"]).expect("the halted copy returns and approves");
    assert_eq!(
        fs::read(copy.join(".run/approved")).expect("the seal reads"),
        approved
    );
    assert!(!copy.join(".run/regressed").exists());
    assert!(!repo.path.join("openspec/changes").join(GAMMA).exists());
}

/// Proves "Approving a draft beside a halted waiting change".
///
/// Covers: rust-approve/approving-a-draft-beside-a-halted-waiting-change
#[test]
fn approving_a_draft_beside_a_halted_waiting_change() {
    let repo = archived_repo("approving_a_draft_beside_a_halted_waiting_change");
    let copy = stacked_copy(&repo, GAMMA);
    write_halt(&copy);
    let draft = repo.path.join("openspec/changes").join(GAMMA);
    copy_tree(&copy, &draft);
    fs::remove_dir_all(draft.join(".run")).expect("the draft has no run folder");
    let proposal = draft.join("proposal.md");
    let text = fs::read_to_string(&proposal).expect("the proposal reads");
    let line = "Draft edited before approval.";
    fs::write(&proposal, format!("{text}\n{line}\n")).expect("the proposal is written");
    approve(&repo.path, &["2"]).expect("the draft approves");
    assert!(
        fs::read_to_string(copy.join("proposal.md"))
            .expect("the stacked proposal reads")
            .contains(line)
    );
    assert!(!copy.join(".run/regressed").exists());
}

/// Proves "Approving after a failed cut".
///
/// Covers: rust-approve/approving-after-a-failed-cut
#[test]
fn approving_after_a_failed_cut() {
    let repo = archived_repo("approving_after_a_failed_cut");
    append_prepare(&repo.path, "exit 3");
    cut(&repo.path, "2").expect_err("the prepare halts the cut");
    let copy = stacked_copy(&repo, GAMMA);
    let error = approve(&repo.path, &["2"]).expect_err("a started cut is refused");
    assert_eq!(
        error.to_string(),
        "approve failed: 002-gamma halted while its worktree was being made; run osq retry 002 change"
    );
    let marker =
        fs::read_to_string(copy.join(".run/regressed/change.md")).expect("the halt marker reads");
    assert!(
        marker.starts_with("---\nreason: stack_cut_failed\n---\n"),
        "{marker}"
    );
    assert!(!repo.path.join("openspec/changes").join(GAMMA).exists());
}

/// Proves a failed cut keeps the tail the configured limits allow.
///
/// Covers: rust-approve/cut-fails-and-resumes
#[test]
fn cut_halt_keeps_the_tail() {
    let cases = [
        (
            "cut_halt_tail_long",
            "printf 'one\\ntwo\\nthree-long\\n'; exit 3",
            2,
            5,
            "two\nthree… (5 more characters)\n",
        ),
        (
            "cut_halt_tail_lines",
            "printf 'alpha\\nbeta\\ngamma\\n'; exit 3",
            2,
            100,
            "beta\ngamma\n",
        ),
        (
            "cut_halt_tail_exact",
            "printf 'abcde\\n'; exit 3",
            2,
            5,
            "abcde\n\n",
        ),
    ];
    for (name, command, lines, chars, expected) in cases {
        let body = halt_body(name, command, lines, chars);
        assert_eq!(body, expected, "{name}");
    }
}

/// Runs a cut whose prepare prints `command`'s output and returns the halt body.
fn halt_body(name: &str, command: &str, lines: u64, chars: u64) -> String {
    let repo = archived_repo(name);
    append_prepare(&repo.path, command);
    append_limits(&repo.path, lines, chars);
    cut(&repo.path, "2").expect_err("the prepare halts the cut");
    let marker = fs::read_to_string(stacked_copy(&repo, GAMMA).join(".run/regressed/change.md"))
        .expect("the halt marker reads");
    marker
        .strip_prefix("---\nreason: stack_cut_failed\n---\n")
        .expect("the marker names the cut failure")
        .to_owned()
}

/// Appends the configured verify excerpt limits to `osq.toml`.
fn append_limits(repo: &Path, lines: u64, chars: u64) {
    let path = repo.join("osq.toml");
    let mut text = fs::read_to_string(&path).expect("osq.toml reads");
    let _ = writeln!(
        text,
        "[limits]\nmarkerOutputLines = {lines}\nmarkerLineChars = {chars}"
    );
    fs::write(path, text).expect("osq.toml is written");
}

/// Checks a row whose decision is to wait.
fn check_wait_row(name: &str, change: impl FnOnce(&Repo)) {
    let repo = stacked_repo(name);
    let copy = stacked_copy(&repo, GAMMA);
    let before = fs::read(copy.join(".run/approved")).expect("the seal reads");
    change(&repo);
    let output = cut(&repo.path, "2").expect("waiting gives an Output");
    assert_eq!(
        output.text,
        format!("{GAMMA} waits for its dependencies\n"),
        "{name}"
    );
    assert!(
        !branches(&repo.path).contains(&GAMMA_BRANCH.to_owned()),
        "{name}: no branch"
    );
    assert_eq!(
        fs::read(copy.join(".run/approved")).expect("the seal reads"),
        before,
        "{name}: the stacked approval is unchanged"
    );
}

/// Checks the row whose dependency landed on the default branch.
fn check_main_row(name: &str) {
    let repo = archived_repo(name);
    git(&repo.path, &["merge", "--ff-only", ALPHA_BRANCH]);
    let tip = git(&repo.path, &["rev-parse", "main"]).trim().to_owned();
    let output = cut(&repo.path, "2").expect("the cut gives an Output");
    assert_eq!(
        output.text,
        format!(
            "stacked {GAMMA} on main: worktree {}\n",
            worktree(&repo, GAMMA).display()
        )
    );
    let commit = first_commit(&repo.path, "main", GAMMA_BRANCH);
    assert_eq!(
        parent(&repo.path, &commit),
        tip,
        "the approved commit's parent"
    );
}

/// Checks the row whose dependency was rejected on its branch.
fn check_rejected_row(name: &str) {
    let repo = stacked_repo(name);
    reject_alpha(&repo);
    let error = cut(&repo.path, "2").expect_err("the rejection halts the cut");
    assert_eq!(
        error.to_string(),
        "approve failed: spec 002 halted (dependency_changed)"
    );
    let marker = fs::read_to_string(stacked_copy(&repo, GAMMA).join(".run/regressed/change.md"))
        .expect("the halt marker reads");
    assert!(
        marker.starts_with("---\nreason: dependency_changed\n---\n"),
        "{marker}"
    );
    assert!(
        marker.contains(&format!(
            "{ALPHA} was rejected or is no longer approved; approve 002 again"
        )),
        "{marker}"
    );
    assert!(!branches(&repo.path).contains(&GAMMA_BRANCH.to_owned()));
}

/// Checks the row whose stacked copy already holds a halt marker.
fn check_halted_row(name: &str) {
    let repo = stacked_repo(name);
    let copy = stacked_copy(&repo, GAMMA);
    let before = fs::read(copy.join(".run/approved")).expect("the seal reads");
    fs::create_dir_all(copy.join(".run/regressed")).expect("the regressed folder is created");
    fs::write(copy.join(".run/regressed/change.md"), "halted\n").expect("the marker is written");
    let error = cut(&repo.path, "2").expect_err("a halted copy is refused");
    assert_eq!(
        error.to_string(),
        "approve failed: 002-gamma is halted; approve 2 again"
    );
    assert_eq!(
        fs::read(copy.join(".run/approved")).expect("the seal reads"),
        before
    );
    assert!(!branches(&repo.path).contains(&GAMMA_BRANCH.to_owned()));
}

/// Runs `approve` with `id` and `--cut`.
fn cut(root: &Path, id: &str) -> Result<Output, FeatureError> {
    approve(root, &[id, "--cut"])
}

/// Builds a repository whose alpha is approved and whose gamma stacks on it.
fn stacked_repo(name: &str) -> Repo {
    let repo = build(name, &[]);
    drop_committed_gamma(&repo.path);
    set_depends(&repo.path, GAMMA, "\"001\"");
    approve(&repo.path, &["1"]).expect("alpha approves");
    approve(&repo.path, &["2"]).expect("gamma stacks");
    repo
}

/// Leaves gamma in the checkout as an uncommitted draft, absent from `main`.
fn drop_committed_gamma(repo: &Path) {
    git(
        repo,
        &[
            "rm",
            "-r",
            "-q",
            "--cached",
            "--",
            "openspec/changes/002-gamma",
        ],
    );
    git(repo, &["commit", "-q", "-m", "drop gamma"]);
}

/// Builds a stacked repository whose alpha is archived on its branch.
fn archived_repo(name: &str) -> Repo {
    let repo = stacked_repo(name);
    archive_alpha(&repo);
    repo
}

/// Moves alpha into its archive on its branch and commits it.
fn archive_alpha(repo: &Repo) {
    let worktree = repo.root.join("worktrees/repo").join(ALPHA);
    let active = worktree.join("openspec/changes").join(ALPHA);
    let archive = worktree.join("openspec/changes/archive");
    fs::create_dir_all(&archive).expect("the archive folder is created");
    fs::rename(&active, archive.join(ALPHA)).expect("alpha moves into the archive");
    git(&worktree, &["add", "-A"]);
    git(&worktree, &["commit", "-q", "-m", "archive alpha"]);
}

/// Moves alpha into rejected history on its branch and commits it.
fn reject_alpha(repo: &Repo) {
    let worktree = repo.root.join("worktrees/repo").join(ALPHA);
    let active = worktree.join("openspec/changes").join(ALPHA);
    let rejected = worktree.join("openspec/changes/rejected");
    fs::create_dir_all(&rejected).expect("the rejected folder is created");
    fs::rename(&active, rejected.join(ALPHA)).expect("alpha moves into rejected history");
    git(&worktree, &["add", "-A"]);
    git(&worktree, &["commit", "-q", "-m", "reject alpha"]);
}

/// Rewrites one change's `depends_on` line to the given YAML list body.
fn set_depends(repo: &Path, folder: &str, ids: &str) {
    let path = repo
        .join("openspec/changes")
        .join(folder)
        .join("proposal.md");
    let text = fs::read_to_string(&path).expect("the proposal reads");
    let text = text.replace("depends_on: []", &format!("depends_on: [{ids}]"));
    fs::write(path, text).expect("the proposal is written");
}

/// Appends a `vcs.prepare` line to `osq.toml`.
fn append_prepare(repo: &Path, command: &str) {
    let path = repo.join("osq.toml");
    let mut text = fs::read_to_string(&path).expect("osq.toml reads");
    let _ = writeln!(text, "prepare = {command:?}");
    fs::write(path, text).expect("osq.toml is written");
}

/// Rewrites `osq.toml` with the worktree root and a `prepare` line.
fn write_config(repo: &Repo, prepare: &str) {
    worktree_support::write_config(
        &repo.path,
        &repo.root.join("worktrees"),
        &[&format!("prepare = {prepare:?}")],
    );
}

/// Writes a halt marker into the stacked change folder `copy`.
fn write_halt(copy: &Path) {
    let regressed = copy.join(".run/regressed");
    fs::create_dir_all(&regressed).expect("the regressed folder is created");
    fs::write(regressed.join("change.md"), "halted\n").expect("the halt marker is written");
}

/// Copies the folder tree `from` to `to`, dot files included.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the target folder is created");
    for entry in fs::read_dir(from).expect("the source folder is read") {
        let entry = entry.expect("the folder entry is read");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry type is read").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("the file is copied");
        }
    }
}

/// The stacked copy of `folder`.
fn stacked_copy(repo: &Repo, folder: &str) -> PathBuf {
    repo.root
        .join("worktrees/repo/.stacked")
        .join(folder)
        .join("openspec/changes")
        .join(folder)
}

/// The worktree copy of `folder`'s change folder.
fn copied(repo: &Repo, folder: &str) -> PathBuf {
    worktree(repo, folder).join("openspec/changes").join(folder)
}

/// The worktree path of `folder`.
fn worktree(repo: &Repo, folder: &str) -> PathBuf {
    repo.root.join("worktrees/repo").join(folder)
}

/// The first commit on `to` after `from`.
fn first_commit(repo: &Path, from: &str, to: &str) -> String {
    git(repo, &["rev-list", "--reverse", &format!("{from}..{to}")])
        .lines()
        .next()
        .expect("the branch gained a commit")
        .to_owned()
}

/// A commit's subject.
fn subject(repo: &Path, commit: &str) -> String {
    git(repo, &["log", "-1", "--format=%s", commit])
        .trim()
        .to_owned()
}

/// A commit's first parent.
fn parent(repo: &Path, commit: &str) -> String {
    git(repo, &["rev-parse", &format!("{commit}^")])
        .trim()
        .to_owned()
}

/// The reason of the last `regressed` event in `copy`'s change stream.
fn last_regression(copy: &Path) -> Option<RegressionReason> {
    let text = fs::read_to_string(copy.join(".run/events/change.jsonl")).ok()?;
    text.lines()
        .filter_map(|line| parse_event_line(line).ok())
        .filter_map(|envelope| match envelope.event {
            Event::Regressed(data) => data.reason,
            _ => None,
        })
        .next_back()
}

/// A fresh empty scratch root under `CARGO_TARGET_TMPDIR`.
fn empty_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}
