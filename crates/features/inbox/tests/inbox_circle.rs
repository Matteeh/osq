//! Proves the inbox names a circle of stacked approvals and leaves out any item
//! without a circle.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Feature, Invocation};
use osq_feature_inbox::InboxFeature;

/// A fresh scratch folder named after the test.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("inbox_circle")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch folder is created");
    root
}

/// A fresh empty scratch home under `CARGO_TARGET_TMPDIR`, named after `root`.
fn home_for(root: &Path) -> PathBuf {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let name = root
        .strip_prefix(base)
        .unwrap_or(root)
        .to_string_lossy()
        .replace(['/', '\\'], "_");
    let home = base.join(format!("{name}_home"));
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).expect("the scratch home is created");
    home
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file's parent exists"))
        .expect("the file's parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Runs git in a folder, failing with both streams when it refuses.
fn git(repo: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo)
        .env("GIT_AUTHOR_NAME", "osq")
        .env("GIT_AUTHOR_EMAIL", "osq@example.com")
        .env("GIT_COMMITTER_NAME", "osq")
        .env("GIT_COMMITTER_EMAIL", "osq@example.com")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {args:?}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Writes the `osq.toml` that turns git on with a scratch worktree root.
fn write_vcs(repo: &Path, worktrees: &Path) {
    write(
        &repo.join("osq.toml"),
        &format!(
            "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\nworktreeRoot = \"{}\"\n",
            worktrees.display()
        ),
    );
}

/// Writes one approved stacked change with one task and its `.run/stacked-on`.
fn stacked_change(
    worktrees: &Path,
    repo: &Path,
    folder: &str,
    title: &str,
    lines: &str,
) -> PathBuf {
    let dir = worktrees
        .join(repo.file_name().expect("the repository has a folder name"))
        .join(".stacked")
        .join(folder)
        .join("openspec/changes")
        .join(folder);
    write(
        &dir.join("proposal.md"),
        &format!("---\ntitle: {title}\nverify: cargo test\n---\n## Goal\n\nGoal.\n"),
    );
    write(
        &dir.join("tasks/1.md"),
        "---\ntitle: When run, it works\n---\n",
    );
    write(&dir.join(".run/approved"), "sha256:0001\n");
    write(&dir.join(".run/stacked-on"), lines);
    dir
}

/// Builds a scratch repository whose only changes are the two approved stacked
/// approvals `001-a` and `002-b` waiting for each other.
fn repository(name: &str) -> (PathBuf, PathBuf) {
    let base = scratch(name);
    let repo = base.join("repo");
    let worktrees = base.join("w");
    fs::create_dir_all(&repo).expect("the repository folder is created");
    fs::create_dir_all(&worktrees).expect("the worktree root is created");
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["config", "user.name", "osq"]);
    git(&repo, &["config", "user.email", "osq@example.com"]);
    write_vcs(&repo, &worktrees);
    git(&repo, &["add", "osq.toml"]);
    git(&repo, &["commit", "-q", "-m", "initial"]);
    stacked_change(&worktrees, &repo, "001-a", "First", "002-b x overlap c\n");
    stacked_change(&worktrees, &repo, "002-b", "Second", "001-a x\n");
    (repo, worktrees)
}

/// Runs the inbox command on `root` with a scratch home.
fn inbox(root: &Path, args: &[&str]) -> String {
    let invocation = Invocation::new(
        root,
        "inbox",
        args.iter().map(|arg| (*arg).to_owned()).collect(),
    );
    InboxFeature::new()
        .with_home(home_for(root))
        .run(&invocation)
        .expect("inbox succeeds")
        .text
}

/// Proves the Needs you group names the circle and its breaking command, in
/// text and JSON.
///
/// Covers: rust-inbox/inbox-names-a-circle
#[test]
fn inbox_names_a_circle() {
    let (repo, _worktrees) = repository("inbox_names_a_circle");
    assert_eq!(
        inbox(&repo, &[]),
        concat!(
            "Needs you\n",
            "  002: Second — 001, 002 wait for each other; after this command, wait for 001 to start, then approve 002 again — osq reject 002 --reason \"waits in a circle\"\n",
            "Running\n",
            "  (none)\n",
            "Landed since last look\n",
            "  (none)\n",
        )
    );
    assert_eq!(
        inbox(&repo, &["--json"]),
        r#"{
  "needsYou": [
    {
      "kind": "waiting-circle",
      "change": {
        "id": "002",
        "title": "Second"
      },
      "task": null,
      "command": "osq reject 002 --reason \"waits in a circle\"",
      "waitingCircle": {
        "changes": [
          "001-a",
          "002-b"
        ],
        "detail": "001, 002 wait for each other; after this command, wait for 001 to start, then approve 002 again"
      }
    }
  ],
  "running": [],
  "landed": []
}
"#
    );

    // A circle whose folders are not listed changes still names the folder to reject.
    let base = scratch("inbox_names_a_circle_without_listed_changes");
    let hidden_repo = base.join("repo");
    let worktrees = base.join("w");
    fs::create_dir_all(&hidden_repo).expect("the repository folder is created");
    fs::create_dir_all(&worktrees).expect("the worktree root is created");
    git(&hidden_repo, &["init", "-q", "-b", "main"]);
    git(&hidden_repo, &["config", "user.name", "osq"]);
    git(&hidden_repo, &["config", "user.email", "osq@example.com"]);
    write_vcs(&hidden_repo, &worktrees);
    stacked_change(&worktrees, &hidden_repo, ".a", "First", ".b x\n");
    stacked_change(&worktrees, &hidden_repo, ".b", "Second", ".a x\n");
    assert_eq!(
        inbox(&hidden_repo, &[]),
        concat!(
            "Needs you\n",
            "  .a:  — .a, .b wait for each other; after this command, change what .a waits for, then approve it again — osq reject .a --reason \"waits in a circle\"\n",
            "Running\n",
            "  (none)\n",
            "Landed since last look\n",
            "  (none)\n",
        )
    );
}

/// Proves a broken circle or git turned off gives no circle item.
///
/// Covers: rust-inbox/no-circle-item
#[test]
fn no_circle_item() {
    let (repo, worktrees) = repository("inbox_no_circle_empty_file");
    let second = stacked_change(&worktrees, &repo, "002-b", "Second", "");
    write(&second.join(".run/stacked-on"), "");
    assert_eq!(inbox(&repo, &[]), "Inbox empty.\n");

    let (repo, worktrees) = repository("inbox_no_circle_git_off");
    write(
        &repo.join("osq.toml"),
        &format!(
            "[vcs]\nenabled = false\nauthor = \"osq <osq@example.com>\"\nworktreeRoot = \"{}\"\n",
            worktrees.display()
        ),
    );
    assert_eq!(inbox(&repo, &[]), "Inbox empty.\n");
}
