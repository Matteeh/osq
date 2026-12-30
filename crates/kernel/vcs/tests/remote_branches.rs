//! Proves fetching and pushing branches of another repository.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use osq_kernel_config::Timeouts;
use osq_kernel_vcs::{GitVcs, Push, Vcs, VcsError};
use support::Scratch;

/// The full command line git runs with the fixed leading arguments.
fn command_line(program: &str, args: &str) -> String {
    format!("{program} -c core.quotepath=false {args}")
}

/// The path as UTF-8 text for git arguments.
fn path_text(path: &Path) -> &str {
    path.to_str().expect("the test path is UTF-8")
}

/// Asserts `error` is `VcsError::Failed` naming `expected`.
fn assert_failed(error: &VcsError, expected: &str) {
    let VcsError::Failed { command, .. } = error else {
        panic!("expected VcsError::Failed naming {expected}, got {error}");
    };
    assert_eq!(command, expected);
}

/// Asserts `error` is `VcsError::Failed` naming `expected` with `phrase`.
fn assert_refused(error: &VcsError, expected: &str, phrase: &str) {
    let VcsError::Failed { command, output } = error else {
        panic!("expected VcsError::Failed naming {expected}, got {error}");
    };
    assert_eq!(command, expected);
    assert!(
        output.contains(phrase),
        "{output:?} does not hold {phrase:?}"
    );
}

/// Creates a bare origin, a local repo with its own branch and tag, and another
/// clone that pushed a commit and a tag to origin.
fn fetch_setup(scratch: &Scratch) -> (PathBuf, PathBuf, PathBuf) {
    let root = scratch.path();
    let origin = root.join("origin.git");
    let local = root.join("local");
    let other = root.join("other");
    let _ = scratch.git(root, &["init", "--bare", "origin.git"]);
    let _ = scratch.git(&origin, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    fs::create_dir_all(&local).expect("create the local folder");
    let _ = scratch.git(&local, &["init", "-b", "main"]);
    let _ = scratch.git(&local, &["remote", "add", "origin", path_text(&origin)]);
    scratch.write("local/a.txt", "a\n");
    let _ = scratch.git(&local, &["add", "a.txt"]);
    let _ = scratch.git(&local, &["commit", "-m", "first"]);
    let _ = scratch.git(&local, &["tag", "local-tag"]);
    let _ = scratch.git(&local, &["branch", "local-branch"]);
    let _ = scratch.git(&local, &["push", "origin", "main"]);
    let _ = scratch.git(root, &["clone", path_text(&origin), "other"]);
    scratch.write("other/b.txt", "b\n");
    let _ = scratch.git(&other, &["add", "b.txt"]);
    let _ = scratch.git(&other, &["commit", "-m", "second"]);
    let _ = scratch.git(&other, &["tag", "other-tag"]);
    let _ = scratch.git(&other, &["push", "origin", "main", "other-tag"]);
    (origin, local, other)
}

/// The branches, tags and status of `local`.
fn local_state(scratch: &Scratch, local: &Path) -> (String, String, String) {
    let heads = scratch.git(
        local,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/heads",
        ],
    );
    let tags = scratch.git(
        local,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/tags",
        ],
    );
    let status = scratch.git(local, &["status", "--porcelain"]);
    (heads, tags, status)
}

/// Proves fetching a branch gets its commit and changes nothing local.
///
/// Covers: rust-vcs/fetch-a-branch
#[test]
fn fetch_a_branch() {
    let scratch = Scratch::new("remote_branches_fetch");
    let (_origin, local, other) = fetch_setup(&scratch);
    let commit = scratch
        .git(&other, &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let before = local_state(&scratch, &local);
    let vcs = scratch.vcs(&local);
    let fetched = vcs.fetch_branch("origin", "main").expect("fetch main");
    assert_eq!(fetched, commit);
    assert_eq!(local_state(&scratch, &local), before);
    assert!(!local.join("b.txt").exists(), "fetch wrote b.txt");
    let missing = vcs
        .fetch_branch("origin", "missing")
        .expect_err("fetch a missing branch");
    assert_failed(
        &missing,
        &command_line("git", "fetch --no-tags origin refs/heads/missing"),
    );
    let nowhere = vcs
        .fetch_branch("nowhere", "main")
        .expect_err("fetch from a missing remote");
    assert_failed(
        &nowhere,
        &command_line("git", "fetch --no-tags nowhere refs/heads/main"),
    );
}

/// The commits the push rows use: the two after origin's first and the one
/// beside them.
struct PushCommits {
    /// The second commit on main.
    second: String,
    /// The third commit on main.
    third: String,
    /// The commit beside the second, branching from the first.
    side: String,
}

/// Commits `contents` at `relative` in `local`, giving the new commit.
fn commit_in(
    scratch: &Scratch,
    local: &Path,
    relative: &str,
    contents: &str,
    message: &str,
) -> String {
    let under = local
        .strip_prefix(scratch.path())
        .expect("the local folder is under the scratch folder")
        .join(relative);
    scratch.write(path_text(&under), contents);
    let _ = scratch.git(local, &["add", relative]);
    let _ = scratch.git(local, &["commit", "-m", message]);
    scratch.git(local, &["rev-parse", "HEAD"]).trim().to_owned()
}

/// Creates a bare origin and a local repo with three commits on main and one
/// beside them, and pushes the first to origin.
fn push_setup(scratch: &Scratch) -> (PathBuf, PathBuf, PushCommits) {
    let root = scratch.path();
    let origin = root.join("origin.git");
    let local = root.join("local");
    let _ = scratch.git(root, &["init", "--bare", "origin.git"]);
    fs::create_dir_all(&local).expect("create the local folder");
    let _ = scratch.git(&local, &["init", "-b", "main"]);
    let _ = scratch.git(&local, &["remote", "add", "origin", path_text(&origin)]);
    let first = commit_in(scratch, &local, "f.txt", "1\n", "first");
    let _ = scratch.git(&local, &["push", "origin", "main"]);
    let second = commit_in(scratch, &local, "f.txt", "2\n", "second");
    let third = commit_in(scratch, &local, "f.txt", "3\n", "third");
    let _ = scratch.git(&local, &["checkout", "-q", "-b", "side", &first]);
    let side = commit_in(scratch, &local, "side.txt", "s\n", "side");
    let _ = scratch.git(&local, &["checkout", "-q", "main"]);
    let commits = PushCommits {
        second,
        third,
        side,
    };
    (origin, local, commits)
}

/// The commit bare origin's `main` names.
fn origin_main(scratch: &Scratch, origin: &Path) -> String {
    scratch
        .git(origin, &["rev-parse", "refs/heads/main"])
        .trim()
        .to_owned()
}

/// Proves pushing a branch accepts a fast-forward, rejects another branch
/// without changing origin, and reports refused and failed pushes.
///
/// Covers: rust-vcs/push-a-branch
#[test]
fn push_a_branch() {
    let scratch = Scratch::new("remote_branches_push");
    let (origin, local, commits) = push_setup(&scratch);
    let vcs = scratch.vcs(&local);
    let second = vcs
        .push_branch("origin", &commits.second, "main")
        .expect("push the second commit");
    assert_eq!(second, Push::Done);
    let before = origin_main(&scratch, &origin);
    let side = vcs
        .push_branch("origin", &commits.side, "main")
        .expect("push the side commit");
    assert_eq!(side, Push::Rejected);
    assert_eq!(origin_main(&scratch, &origin), before);
    let third = vcs
        .push_branch("origin", &commits.third, "main")
        .expect("push the third commit");
    assert_eq!(third, Push::Done);
    let fourth = commit_in(&scratch, &local, "f.txt", "4\n", "fourth");
    let hook = origin.join("hooks/pre-receive");
    std::os::unix::fs::symlink("/bin/false", &hook).expect("install the refusing hook");
    let refused = vcs
        .push_branch("origin", &fourth, "main")
        .expect_err("the hook refuses the fourth commit");
    let command = command_line(
        "git",
        &format!("push --porcelain origin {fourth}:refs/heads/main"),
    );
    assert_refused(&refused, &command, "[remote rejected]");
    let nowhere = vcs
        .push_branch("nowhere", &fourth, "main")
        .expect_err("push to a missing remote");
    let command = command_line(
        "git",
        &format!("push --porcelain nowhere {fourth}:refs/heads/main"),
    );
    assert_refused(&nowhere, &command, "does not appear to be a git repository");
}

/// The limits the remote timeout rows use.
fn remote_limits() -> Timeouts {
    Timeouts {
        git_remote: Duration::from_millis(200),
        ..Timeouts::default()
    }
}

/// The committed fake git script the remote timeout rows run in place.
fn fake_git() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-git.sh")
}

/// A `GitVcs` on the fake git script, in its own folder `name`, slow on `slow`.
fn slow_remote_vcs(name: &str, slow: &str) -> GitVcs {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create the test folder");
    GitVcs::new(&root)
        .with_program(fake_git().to_str().expect("the test path is UTF-8"))
        .with_env("OSQ_FAKE_SLOW", slow)
        .with_timeouts(&remote_limits())
}

/// One row's call under test, with its result discarded.
type Call = fn(&GitVcs) -> Result<(), VcsError>;

/// Asserts a remote call timed out with the 200ms limit within ten seconds.
fn assert_timed_out(
    label: &str,
    result: Result<(), VcsError>,
    fake: &Path,
    args: &str,
    elapsed: Duration,
) {
    let error = result.expect_err("the slow command must fail");
    let VcsError::TimedOut { command, limit } = &error else {
        panic!("{label}: expected VcsError::TimedOut, got {error}");
    };
    let expected = format!("{} -c core.quotepath=false {args}", fake.display());
    assert_eq!(command, &expected, "{label}");
    assert_eq!(*limit, Duration::from_millis(200), "{label}");
    assert_eq!(
        error.to_string(),
        format!("{expected} timed out after 200ms"),
        "{label}"
    );
    assert!(
        std::error::Error::source(&error).is_none(),
        "{label}: a timeout has no source"
    );
    assert!(
        elapsed < Duration::from_secs(10),
        "{label}: took {elapsed:?}"
    );
}

/// Proves fetch and push time out under the `git_remote` limit.
///
/// Covers: rust-vcs/remote-commands-that-run-out-of-time
#[test]
fn remote_commands_that_run_out_of_time() {
    let fake = fake_git();
    let rows: [(&str, &str, &str, Call); 2] = [
        (
            "fetch",
            "fetch",
            "fetch --no-tags origin refs/heads/main",
            |vcs| vcs.fetch_branch("origin", "main").map(|_| ()),
        ),
        (
            "push",
            "push",
            "push --porcelain origin abc123:refs/heads/main",
            |vcs| vcs.push_branch("origin", "abc123", "main").map(|_| ()),
        ),
    ];
    for (label, slow, args, call) in rows {
        let vcs = slow_remote_vcs(&format!("remote_timeout_{label}"), slow);
        let started = Instant::now();
        let result = call(&vcs);
        let elapsed = started.elapsed();
        assert_timed_out(label, result, &fake, args, elapsed);
    }
}
