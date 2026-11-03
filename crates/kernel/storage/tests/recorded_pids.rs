//! Proves reading every pid osq records for a live run of a project.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{read_recorded_pids, watch_state_dir};

/// A fresh temporary folder for one case, with nothing left at its name.
fn temp_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("recorded_pids")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the fixture folder");
    folder
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(
        path.parent()
            .expect("get the fixture file's parent directory"),
    )
    .expect("create the fixture file's parent directory");
    fs::write(path, text).expect("write the fixture file");
}

/// A `.run/plan-run.md` with the case's outcome and optional pid.
fn plan_run(outcome: &str, pid: Option<&str>) -> String {
    let pid = pid.map_or_else(String::new, |pid| format!("pid: {pid}\n"));
    format!("---\noutcome: {outcome}\nchanged: []\nat: 2026-10-26T10:00:00.000Z\n{pid}---\n")
}

/// Proves the "Recorded pids" scenario.
///
/// Covers: rust-storage/recorded-pids
#[test]
fn recorded_pids() {
    let project = temp_folder("scenario");
    let home = temp_folder("scenario_home");
    let first = project.join("openspec").join("changes").join("001-a");
    write(
        &first.join(".run/running/1.pid"),
        r#"{"pid":101,"startedAt":1}"#,
    );
    write(&first.join(".run/locks/2.pid"), r#"{"pid":102}"#);
    write(&first.join(".run/running/3.pid"), "not json");
    write(&first.join(".run/running/notes.txt"), r#"{"pid":103}"#);
    write(
        &first.join(".run/plan-run.md"),
        "---\noutcome: running\nchanged: []\nat: 2026-10-26T10:00:00.000Z\npid: 104\n---\n",
    );
    let second = project.join("openspec").join("changes").join("002-b");
    write(&second.join(".run/running/1.pid"), r#"{"pid":0}"#);
    write(
        &second.join(".run/plan-run.md"),
        "---\noutcome: ready\nchanged: []\nat: 2026-10-26T10:00:00.000Z\npid: 105\n---\n",
    );

    let expected = BTreeSet::from([101, 102, 104]);
    let actual = read_recorded_pids(&project, &home, &[first, second]);
    assert_eq!(actual, expected);
}

/// Proves values that do not name a positive pid, or do not read, add nothing.
///
/// Covers: rust-storage/recorded-pids
#[test]
fn recorded_pids_skip_unusable_values() {
    let project = temp_folder("edges");
    let home = temp_folder("edges_home");
    let rows = [
        ("negative_lock", Some(r#"{"pid":-1}"#), None),
        ("zero_lock", Some(r#"{"pid":0}"#), None),
        ("max_lock", Some(r#"{"pid":9223372036854775807}"#), None),
        ("no_pid_plan", None, Some(plan_run("running", None))),
        ("zero_plan", None, Some(plan_run("running", Some("0")))),
        ("negative_plan", None, Some(plan_run("running", Some("-1")))),
        (
            "string_plan",
            None,
            Some(plan_run("running", Some("\"104\""))),
        ),
        (
            "wrong_outcome_plan",
            None,
            Some(plan_run("ready", Some("105"))),
        ),
        (
            "positive_plan",
            None,
            Some(plan_run("running", Some("107"))),
        ),
        ("bad_plan", None, Some(String::from("---\npid: [\n---\n"))),
        (
            "no_frontmatter_plan",
            None,
            Some(String::from("pid: 106\n")),
        ),
        ("absent", None, None),
    ];

    let mut folders = Vec::new();
    for (name, lock, plan) in rows {
        let folder = project.join(name);
        if let Some(text) = lock {
            write(&folder.join(".run/running/1.pid"), text);
        }
        if let Some(text) = &plan {
            write(&folder.join(".run/plan-run.md"), text);
        }
        folders.push(folder);
    }

    let expected = BTreeSet::from([107, i64::MAX.unsigned_abs()]);
    let actual = read_recorded_pids(&project, &home, &folders);
    assert_eq!(actual, expected);
}

/// Proves the live service and watcher pids of the watch state are recorded.
///
/// Covers: rust-storage/recorded-pids
#[test]
fn recorded_pids_include_watch_state() {
    let project = temp_folder("watch");
    let home = temp_folder("watch_home");
    let dir = watch_state_dir(&project, &home);
    let service = u64::from(std::process::id());
    let watcher = 1_u64;
    write(
        &dir.join("service.json"),
        &format!(r#"{{"pid":{service},"startedAt":"s","log":"l"}}"#),
    );
    write(
        &dir.join("watcher.json"),
        &format!(
            r#"{{"pid":{watcher},"mode":"terminal","version":"0.3.0","commit":"abc1234","startedAt":"s","waiting":null}}"#
        ),
    );

    let expected = BTreeSet::from([service, watcher]);
    assert_eq!(read_recorded_pids(&project, &home, &[]), expected);
}
