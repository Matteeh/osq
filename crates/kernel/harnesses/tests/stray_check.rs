//! Proves the doctor and inbox text for a stray check.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_harnesses::{Stray, StrayCheck, StrayRules, stray_check};

/// Builds one stray with the row's values.
fn stray(pid: u64, age: u64, cwd: &str, command: &str, ignores_term: bool) -> Stray {
    Stray {
        pid,
        age_seconds: age,
        cwd: PathBuf::from(cwd),
        command: String::from(command),
        ignores_term,
    }
}

/// Proves the "Stray check lines" scenario.
///
/// Covers: rust-harnesses/stray-check-lines
#[test]
fn stray_check_lines() {
    let not_run = StrayCheck::NotRun {
        proc_root: PathBuf::from("/proc"),
    };
    assert_eq!(
        not_run.doctor_line().as_deref(),
        Some("[warn] stray-processes: not run: /proc is missing")
    );
    assert_eq!(not_run.count(), 0);

    let empty = StrayCheck::Found(Vec::new());
    assert_eq!(empty.doctor_line(), None);
    assert_eq!(empty.count(), 0);

    let one = StrayCheck::Found(vec![stray(
        9,
        237_600,
        "/tmp/osq-a",
        "sh -c trap '' TERM; echo started; for i in 1 2 3 4 5 6 7 8 9; do sleep 9; done",
        true,
    )]);
    assert_eq!(
        one.doctor_line().as_deref(),
        Some(
            "[warn] stray-processes: 1 stray process: pid 9, 2d 18h, /tmp/osq-a, \
             sh -c trap '' TERM; echo started; for i in 1 2 3 4 5 6 7 8 9… (kill -9 9)"
        )
    );
    assert_eq!(one.count(), 1);

    let two = StrayCheck::Found(vec![
        stray(9, 3720, "/w/1", "sleep 8", false),
        stray(12, 59, "/w/2", "cat", false),
    ]);
    assert_eq!(
        two.doctor_line().as_deref(),
        Some(
            "[warn] stray-processes: 2 stray processes: pid 9, 1h 2m, /w/1, sleep 8 (kill 9); \
             pid 12, 0m, /w/2, cat (kill 12)"
        )
    );
    assert_eq!(two.count(), 2);
}

/// Proves the age and command cuts at their boundaries.
///
/// Covers: rust-harnesses/stray-check-lines
#[test]
fn stray_check_line_boundaries() {
    let day = StrayCheck::Found(vec![stray(1, 86_400, "/w", "a", false)]);
    assert!(
        day.doctor_line()
            .is_some_and(|line| line.contains(", 1d 0h, "))
    );

    let hour = StrayCheck::Found(vec![stray(1, 3600, "/w", "a", false)]);
    assert!(
        hour.doctor_line()
            .is_some_and(|line| line.contains(", 1h 0m, "))
    );

    let sixty = "x".repeat(60);
    let exact = StrayCheck::Found(vec![stray(1, 0, "/w", &sixty, false)]);
    assert!(
        exact
            .doctor_line()
            .is_some_and(|line| line.contains(&format!(", {sixty} (kill 1)")))
    );

    let sixty_one = "y".repeat(61);
    let longer = StrayCheck::Found(vec![stray(1, 0, "/w", &sixty_one, false)]);
    assert!(
        longer
            .doctor_line()
            .is_some_and(|line| line.contains(&format!(", {}… (kill 1)", "y".repeat(60))))
    );

    let unicode = "é".repeat(61);
    let folded = StrayCheck::Found(vec![stray(1, 0, "/w", &unicode, false)]);
    assert!(
        folded
            .doctor_line()
            .is_some_and(|line| line.contains(&format!(", {}… (kill 1)", "é".repeat(60))))
    );
}

/// A fresh temporary folder for one case.
fn temp_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("stray_check")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent folder"))
        .expect("the parent folder is created");
    fs::write(path, text).expect("the file is written");
}

/// Proves `stray_check` turns a missing table into `NotRun` and a table into `Found`.
///
/// Covers: rust-harnesses/stray-check-lines
#[test]
fn stray_check_reads_the_table() {
    let rules = StrayRules::for_project(
        Path::new("/p"),
        Path::new("/w"),
        Path::new("/h"),
        Path::new("/tmp"),
        BTreeSet::new(),
        2700,
    );
    let root = temp_folder("table");
    let missing = root.join("missing");
    assert_eq!(
        stray_check(&missing, &rules),
        StrayCheck::NotRun {
            proc_root: missing.clone(),
        }
    );

    let proc_root = root.join("proc");
    write(&proc_root.join("uptime"), "5000.0 1.0\n");
    let pid = proc_root.join("42");
    fs::create_dir_all(&pid).expect("the pid folder is created");
    write(
        &pid.join("stat"),
        "42 (sh) S 1 42 42 0 0 1 2 3 4 5 6 7 8 9 10 11 12 13 100000 0 0",
    );
    write(&pid.join("cmdline"), "sleep\09\0");
    std::os::unix::fs::symlink("/tmp/osq-run/sub", pid.join("cwd"))
        .expect("the cwd symlink is created");

    assert_eq!(
        stray_check(&proc_root, &rules),
        StrayCheck::Found(vec![Stray {
            pid: 42,
            age_seconds: 4000,
            cwd: PathBuf::from("/tmp/osq-run/sub"),
            command: String::from("sleep 9"),
            ignores_term: false,
        }])
    );
}
