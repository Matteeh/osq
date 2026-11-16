//! Proves the verify script fails on a lock file that does not match the manifests.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One lock file the verify script is run against.
struct LockRow {
    /// The fixture lock file to install as `Cargo.lock`.
    lock: &'static str,
    /// Whether the verify script must accept that lock.
    accepted: bool,
}

/// Proves verify accepts the fixture's lock and rejects a stale one.
///
/// Covers: rust-core/verify-fails-on-a-stale-lock
#[test]
#[ignore = "corpus test: runs the repository's verify script"]
fn verify_fails_on_a_stale_lock() {
    let root = workspace_root();
    let fixture = root.join("crates/core/tests/fixtures/locked");
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("verify_locked_corpus");
    let _ = fs::remove_dir_all(&scratch);
    for row in [
        LockRow {
            lock: "Cargo.lock",
            accepted: true,
        },
        LockRow {
            lock: "stale.lock",
            accepted: false,
        },
    ] {
        let case = scratch.join(row.lock);
        let outcome = run_case(&root, &fixture, &case, row.lock);
        assert_eq!(
            outcome.before,
            outcome.after,
            "{} rewrote Cargo.lock",
            case.display()
        );
        if row.accepted {
            assert!(
                outcome.success,
                "{} rejected the fixture's own lock: {}",
                case.display(),
                outcome.stderr
            );
        } else {
            assert!(!outcome.success, "{} accepted a stale lock", case.display());
            assert!(
                outcome.stderr.contains("--locked"),
                "{} did not name --locked: {}",
                case.display(),
                outcome.stderr
            );
        }
    }
}

/// What one run of the verify script in a scratch folder produced.
struct Outcome {
    /// The lock file's bytes before the run.
    before: Vec<u8>,
    /// The lock file's bytes after the run.
    after: Vec<u8>,
    /// Whether the script exited successfully.
    success: bool,
    /// The script's standard error.
    stderr: String,
}

/// Copies the script, toolchain and fixture into `case`, then runs the script.
fn run_case(root: &Path, fixture: &Path, case: &Path, lock: &str) -> Outcome {
    let _ = fs::remove_dir_all(case);
    fs::create_dir_all(case.join("scripts")).expect("the scratch scripts folder is created");
    fs::copy(
        root.join("scripts/verify-rust.sh"),
        case.join("scripts/verify-rust.sh"),
    )
    .expect("the verify script is copied");
    fs::copy(
        root.join("rust-toolchain.toml"),
        case.join("rust-toolchain.toml"),
    )
    .expect("the toolchain file is copied");
    copy_dir(fixture, case);
    fs::copy(fixture.join(lock), case.join("Cargo.lock")).expect("the row lock is installed");
    let before = fs::read(case.join("Cargo.lock")).expect("the lock file reads");
    let output = Command::new("sh")
        .arg("scripts/verify-rust.sh")
        .current_dir(case)
        .env_remove("OSQ_DIFF")
        .env("CARGO_TARGET_DIR", case.join("target"))
        .output()
        .expect("the verify script runs");
    let after = fs::read(case.join("Cargo.lock")).expect("the lock file still reads");
    Outcome {
        before,
        after,
        success: output.status.success(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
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

/// Copies a directory's files and subdirectories into `destination`.
fn copy_dir(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("the destination folder is created");
    for entry in fs::read_dir(source).expect("the source folder reads") {
        let entry = entry.expect("one directory entry reads");
        let path = entry.path();
        let target = destination.join(entry.file_name());
        if path.is_dir() {
            copy_dir(&path, &target);
        } else {
            fs::copy(&path, &target).expect("one fixture file is copied");
        }
    }
}
