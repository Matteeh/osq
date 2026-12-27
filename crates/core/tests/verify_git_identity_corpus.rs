//! Proves the Rust verify script hides the machine's git identity from every
//! command it runs.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Runs the verify script with a recording cargo stub and checks that every
/// cargo call it makes sees no git author or committer.
///
/// Covers: rust-core/verify-script-hides-the-machine-s-git-identity
#[test]
#[ignore = "corpus test: runs the repository's verify script"]
fn verify_script_hides_the_machine_git_identity() {
    let root = workspace_root();
    let fixture_dir = root.join("crates/core/tests/fixtures/git-identity");
    let pinned = pinned_channel(&root.join("rust-toolchain.toml"));
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("verify_git_identity_corpus");
    let _ = fs::remove_dir_all(&scratch);
    let home = scratch.join("home");
    fs::create_dir_all(&home).expect("the scratch home is created");
    fs::write(
        home.join(".gitconfig"),
        "[user]\n\tname = Machine User\n\temail = machine@example.com\n",
    )
    .expect("the home .gitconfig is written");
    let diff = scratch.join("change.diff");
    fs::write(
        &diff,
        "diff --git a/crates/core/src/lib.rs b/crates/core/src/lib.rs\n",
    )
    .expect("the diff file is written");
    let log = scratch.join("cargo.log");
    fs::write(&log, b"").expect("the cargo log is created");
    let output = Command::new("sh")
        .arg("scripts/verify-rust.sh")
        .current_dir(&root)
        .env_remove("GIT_CONFIG_GLOBAL")
        .env_remove("GIT_CONFIG_NOSYSTEM")
        .env_remove("GIT_CONFIG_COUNT")
        .env_remove("GIT_CONFIG_KEY_0")
        .env_remove("GIT_CONFIG_VALUE_0")
        .env("HOME", &home)
        .env("PATH", path_with_stub(&fixture_dir))
        .env("OSQ_DIFF", &diff)
        .env("EMAIL", "machine@example.com")
        .env("GIT_AUTHOR_NAME", "Machine Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.com")
        .env("GIT_COMMITTER_NAME", "Machine Committer")
        .env("GIT_COMMITTER_EMAIL", "committer@example.com")
        .env(
            "OSQ_GIT_IDENTITY_CARGO_VERSION",
            format!("cargo {pinned} (stub)"),
        )
        .env("OSQ_GIT_IDENTITY_CARGO_LOG", &log)
        .output()
        .expect("the verify script runs");
    assert_success(&output);
    let recorded = fs::read_to_string(&log).expect("the cargo log reads");
    let lines: Vec<&str> = recorded.lines().collect();
    let expected = ["fmt", "clippy", "doc", "nextest", "test", "mutants"];
    assert_eq!(
        lines.len(),
        expected.len(),
        "the six calls are recorded, got:\n{recorded}"
    );
    for (line, name) in lines.iter().zip(expected) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(
            fields.len(),
            3,
            "a log line holds the command and two statuses: {line}"
        );
        assert_eq!(fields[0], name, "the calls run in order:\n{recorded}");
        assert_eq!(
            fields[1], "false",
            "no author identity in {name}:\n{recorded}"
        );
        assert_eq!(
            fields[2], "false",
            "no committer identity in {name}:\n{recorded}"
        );
    }
}

/// The workspace root, two folders up from the `osq-core` manifest.
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the workspace root is two folders above crates/core")
        .to_path_buf()
}

/// Reads the value of the `channel` key in `rust-toolchain.toml`.
fn pinned_channel(toolchain: &Path) -> String {
    let text = fs::read_to_string(toolchain).expect("rust-toolchain.toml reads");
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("channel"))
        .expect("rust-toolchain.toml names a channel");
    let (_, value) = line
        .split_once('=')
        .expect("the channel line holds an equals sign");
    value.trim().trim_matches('"').to_string()
}

/// Builds `PATH` with the cargo stub's folder first.
fn path_with_stub(stub_dir: &Path) -> OsString {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs = vec![stub_dir.to_path_buf()];
    dirs.extend(std::env::split_paths(&path));
    std::env::join_paths(dirs).expect("the stub folder joins PATH")
}

/// Asserts the verify script succeeded, showing its output when it did not.
fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "verify failed with {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
