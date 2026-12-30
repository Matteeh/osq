//! Proves the overview commands' git process count and damage tolerance with
//! the built binary.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output as ProcessOutput};

/// The path of the built binary under test.
const BINARY: &str = env!("CARGO_BIN_EXE_osq");

/// The five overview command lines the scenarios run.
const COMMANDS: [&[&str]; 5] = [
    &["status"],
    &["inbox"],
    &["inbox", "--json"],
    &[],
    &["--json"],
];

/// One command's output and how many git processes it started.
struct Run {
    /// The process output.
    output: ProcessOutput,
    /// How many files the git processes wrote to the trace folder.
    git_processes: usize,
}

/// A fresh canonical scratch folder under `CARGO_TARGET_TMPDIR`.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("overview")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch folder is created");
    fs::canonicalize(root).expect("the scratch folder resolves")
}

/// A repository with `count` landed archived changes on `main`.
fn repository(name: &str, count: usize) -> (PathBuf, PathBuf) {
    let base = scratch(name);
    let root = base.join("repo");
    fs::create_dir_all(&root).expect("the repository folder is created");
    write(
        &root.join("osq.toml"),
        "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n",
    );
    for index in 1..=count {
        let folder = root
            .join("openspec/changes/archive")
            .join(format!("{index:03}-landed"));
        write(&folder.join("proposal.md"), &proposal(index));
        write(
            &folder.join(".run/events/change.jsonl"),
            "{\"type\":\"archived\",\"timestamp\":\"2026-10-01T10:00:00.000Z\",\"data\":{\"commit\":\"0000000\"}}\n",
        );
    }
    git(&base, &root, &["init", "-q", "-b", "main"]);
    git(&base, &root, &["config", "commit.gpgSign", "false"]);
    git(&base, &root, &["add", "-A"]);
    git(&base, &root, &["commit", "-q", "-m", "landed"]);
    let root = fs::canonicalize(root).expect("the repository resolves");
    (base, root)
}

/// A change proposal with the given number as its title.
fn proposal(index: usize) -> String {
    format!(
        "---\ntitle: Landed {index}\nverify: node -e 0\nfeatures:\n  reads: []\n---\n## Goal\n\nLanded {index}.\n"
    )
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Runs git in `dir` with isolated settings and the fixed identity.
fn git(ceiling: &Path, dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", ceiling)
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "maintenance.auto")
        .env("GIT_CONFIG_VALUE_0", "false")
        .env("GIT_AUTHOR_NAME", "osq")
        .env("GIT_AUTHOR_EMAIL", "osq@example.com")
        .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00+0000")
        .env("GIT_COMMITTER_NAME", "osq")
        .env("GIT_COMMITTER_EMAIL", "osq@example.com")
        .env("GIT_COMMITTER_DATE", "2000-01-01T00:00:00+0000")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed in {}: {}",
        args.join(" "),
        dir.display(),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Runs the built binary in `root` with a fresh home and empty trace folder.
fn run(base: &Path, name: &str, root: &Path, arguments: &[&str]) -> Run {
    let home = scratch(&format!("{name}-home"));
    let trace = scratch(&format!("{name}-trace"));
    let output = Command::new(BINARY)
        .args(arguments)
        .current_dir(root)
        .env("HOME", &home)
        .env("GIT_TRACE2_EVENT", &trace)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", base)
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "maintenance.auto")
        .env("GIT_CONFIG_VALUE_0", "false")
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .output()
        .expect("the binary runs");
    let git_processes = fs::read_dir(&trace)
        .expect("the trace folder reads")
        .count();
    Run {
        output,
        git_processes,
    }
}

/// A process's stderr as text.
fn stderr(output: &ProcessOutput) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Proves each overview command starts as many git processes for twelve landed
/// changes as for two.
///
/// Covers: rust-cli/git-processes-for-two-archive-sizes
#[test]
fn git_processes_for_two_archive_sizes() {
    let (small_base, small_root) = repository("processes_two", 2);
    let (large_base, large_root) = repository("processes_twelve", 12);
    for (index, arguments) in COMMANDS.iter().enumerate() {
        let small = run(
            &small_base,
            &format!("processes-{index}-two"),
            &small_root,
            arguments,
        );
        assert!(
            small.output.status.success(),
            "two {arguments:?}: {}",
            stderr(&small.output)
        );
        assert!(small.git_processes >= 1, "two {arguments:?} starts git");
        let large = run(
            &large_base,
            &format!("processes-{index}-twelve"),
            &large_root,
            arguments,
        );
        assert!(
            large.output.status.success(),
            "twelve {arguments:?}: {}",
            stderr(&large.output)
        );
        assert!(large.git_processes >= 1, "twelve {arguments:?} starts git");
        assert_eq!(
            large.git_processes, small.git_processes,
            "git processes for {arguments:?}"
        );
    }
}

/// Proves a damaged landed change the inbox does not list changes nothing.
///
/// Covers: rust-cli/damaged-archived-change
#[test]
fn damaged_archived_change() {
    let (base, root) = repository("damaged", 12);
    let mut before = Vec::new();
    for (index, arguments) in COMMANDS.iter().enumerate() {
        let result = run(&base, &format!("damaged-before-{index}"), &root, arguments);
        assert!(
            result.output.status.success(),
            "before {arguments:?}: {}",
            stderr(&result.output)
        );
        before.push(result.output);
    }
    let damaged = root.join("openspec/changes/archive/012-landed");
    fs::write(damaged.join("proposal.md"), [0xff, 0xfe, b'\n'])
        .expect("the damaged proposal is written");
    fs::write(damaged.join(".run/events/change.jsonl"), "not json")
        .expect("the damaged change stream is written");
    for (index, arguments) in COMMANDS.iter().enumerate() {
        let result = run(&base, &format!("damaged-after-{index}"), &root, arguments);
        assert!(
            result.output.status.success(),
            "after {arguments:?}: {}",
            stderr(&result.output)
        );
        assert_eq!(result.output.stdout, before[index].stdout, "{arguments:?}");
    }
}
