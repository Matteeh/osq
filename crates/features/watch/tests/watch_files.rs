//! Proves the watch service's records, its capped log, and the program's
//! build key.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use osq_feature_watch::{
    append_watch_log, build_changed, build_key, record_names_pid, remove_watch_record,
    write_service_record, write_watcher_record,
};
use osq_kernel_storage::{
    ServiceRecord, WatcherMode, WatcherRecord, read_watch_state, watch_state_dir,
};

/// The epoch time "2026-11-05T10:00:00.000Z" stands for.
const NOW_MS: i64 = 1_793_872_800_000;

/// The fixed-form time [`NOW_MS`] stands for.
const NOW: &str = "2026-11-05T10:00:00.000Z";

/// A fresh scratch folder under `CARGO_TARGET_TMPDIR`, named after its case.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("watch_files")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch folder is created");
    root
}

/// Asserts a record file holds exactly one line, ending with `\n`.
fn assert_one_line(path: &Path) {
    let content = fs::read_to_string(path).expect("the record reads");
    assert!(
        content.ends_with('\n'),
        "{} ends with a newline",
        path.display()
    );
    assert_eq!(
        content.lines().count(),
        1,
        "{} holds one line",
        path.display()
    );
}

/// Sets a file's modified time one minute later, its bytes unchanged.
fn set_later(path: &Path) {
    let modified = fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .expect("the file has a modified time");
    let file = fs::File::options()
        .write(true)
        .open(path)
        .expect("the file opens");
    file.set_modified(modified + Duration::from_secs(60))
        .expect("the modified time is set");
}

/// Proves each record reads back through rust-storage's reader.
///
/// Covers: rust-watch/written-records-read-back
#[test]
fn written_records_read_back() {
    let pid = std::process::id();
    let project = scratch("written-service");
    let home = project.join("home");
    let dir = watch_state_dir(&project, &home);
    let log = dir.join("watch.log");
    write_service_record(&dir, pid, NOW_MS, &log).expect("the service record is written");
    assert_eq!(
        read_watch_state(&project, &home).service,
        Some(ServiceRecord {
            pid: u64::from(pid),
            started_at: NOW.to_owned(),
            log: log.to_string_lossy().into_owned(),
        })
    );
    assert_one_line(&dir.join("service.json"));

    let rows = [
        ("terminal", WatcherMode::Terminal),
        ("background", WatcherMode::Background),
    ];
    for (name, mode) in rows {
        let project = scratch(&format!("written-watcher-{name}"));
        let home = project.join("home");
        let dir = watch_state_dir(&project, &home);
        write_watcher_record(&dir, pid, mode, NOW_MS).expect("the watcher record is written");
        assert_eq!(
            read_watch_state(&project, &home).watcher,
            Some(WatcherRecord {
                pid: u64::from(pid),
                mode,
                version: env!("CARGO_PKG_VERSION").to_owned(),
                commit: "rust".to_owned(),
                started_at: NOW.to_owned(),
                waiting: None,
            }),
            "{name}"
        );
        assert_one_line(&dir.join("watcher.json"));
    }
}

/// Proves the timestamp writer through records across era, leap-year and
/// month edges.
///
/// Covers: rust-watch/written-records-read-back
#[test]
fn record_timestamps_across_edges() {
    let pid = std::process::id();
    let root = scratch("record-timestamps");
    let home = root.join("home");
    let rows: [(i64, &str); 16] = [
        (-62_162_121_600_000, "0000-02-29T00:00:00.000Z"),
        (-62_162_035_200_001, "0000-02-29T23:59:59.999Z"),
        (-62_162_035_200_000, "0000-03-01T00:00:00.000Z"),
        (-62_135_596_800_000, "0001-01-01T00:00:00.000Z"),
        (-59_006_316_303_211, "0100-03-01T12:34:56.789Z"),
        (-49_539_254_400_001, "0400-02-29T23:59:59.999Z"),
        (-11_670_998_400_000, "1600-02-29T00:00:00.000Z"),
        (-1, "1969-12-31T23:59:59.999Z"),
        (0, "1970-01-01T00:00:00.000Z"),
        (951_804_428_009, "2000-02-29T06:07:08.009Z"),
        (1_709_208_000_000, "2024-02-29T12:00:00.000Z"),
        (1_735_689_599_999, "2024-12-31T23:59:59.999Z"),
        (1_735_689_600_000, "2025-01-01T00:00:00.000Z"),
        (1_792_231_200_000, "2026-10-17T10:00:00.000Z"),
        (13_574_563_200_000, "2400-02-29T00:00:00.000Z"),
        (253_402_300_799_999, "9999-12-31T23:59:59.999Z"),
    ];
    for (index, (ms, expected)) in rows.iter().enumerate() {
        let project = root.join(format!("project-{index}"));
        let dir = watch_state_dir(&project, &home);
        write_service_record(&dir, pid, *ms, &dir.join("watch.log"))
            .expect("the service record is written");
        let state = read_watch_state(&project, &home);
        let record = state.service.expect("the service record reads back");
        assert_eq!(record.started_at, *expected, "{ms}");
    }
}

/// Proves a record names a pid only when its `pid` is that number.
///
/// Covers: rust-watch/records-name-a-pid
#[test]
fn records_name_a_pid() {
    let rows: [(Option<&str>, bool, bool); 5] = [
        (
            Some("{\"pid\":42,\"startedAt\":\"s\",\"log\":\"l\"}\n"),
            true,
            true,
        ),
        (
            Some("{\"pid\":43,\"startedAt\":\"s\",\"log\":\"l\"}\n"),
            false,
            false,
        ),
        (Some("{\"pid\":\"42\"}\n"), false, false),
        (Some("not json\n"), false, false),
        (None, false, false),
    ];
    for (index, (text, names, removed)) in rows.iter().enumerate() {
        let dir = scratch(&format!("pid-{index}"));
        if let Some(text) = text {
            fs::write(dir.join("service.json"), text).expect("the record is written");
        }
        assert_eq!(record_names_pid(&dir, "service", 42), *names, "{text:?}");
        assert_eq!(
            remove_watch_record(&dir, "service", 42).expect("the removal runs"),
            *removed,
            "{text:?}"
        );
        let present = text.is_some();
        assert_eq!(
            dir.join("service.json").exists(),
            present && !*removed,
            "{text:?} is removed exactly when the removal gave true"
        );
    }
}

/// Proves the log's lines carry the fixed-form timestamp and its message.
///
/// Covers: rust-watch/log-lines
#[test]
fn log_lines() {
    let root = scratch("log-lines");
    let log = root.join("state").join("watch.log");
    append_watch_log(&log, 1000, NOW_MS, "one").expect("the first line is appended");
    append_watch_log(&log, 1000, NOW_MS, "two words").expect("the second line is appended");
    assert_eq!(
        fs::read_to_string(&log).expect("the log reads"),
        format!("{NOW} one\n{NOW} two words\n")
    );
}

/// Proves a log over the cap moves to `watch.log.1` before the line is added.
///
/// Covers: rust-watch/log-cap
#[test]
fn log_cap() {
    let rows = [
        ("123456789\n", format!("123456789\n{NOW} m\n"), "old\n"),
        ("1234567890\n", format!("{NOW} m\n"), "1234567890\n"),
    ];
    for (index, (before, after, older)) in rows.iter().enumerate() {
        let root = scratch(&format!("log-cap-{index}"));
        let log = root.join("watch.log");
        fs::write(&log, before).expect("the log is written");
        fs::write(root.join("watch.log.1"), "old\n").expect("the older copy is written");
        append_watch_log(&log, 10, NOW_MS, "m").expect("the line is appended");
        assert_eq!(
            fs::read_to_string(&log).expect("the log reads"),
            *after,
            "{before:?}"
        );
        assert_eq!(
            fs::read_to_string(root.join("watch.log.1")).expect("the older copy reads"),
            *older,
            "{before:?}"
        );
    }
}

/// Proves a rewritten, retimed or removed program decides a new build.
///
/// Covers: rust-watch/build-changes
#[test]
fn build_changes() {
    for step in ["nothing", "rewrite", "modified", "remove"] {
        let root = scratch(&format!("build-{step}"));
        let path = root.join("osq");
        fs::write(&path, "one").expect("the program is written");
        let start = build_key(&path).expect("the file gives a key");
        match step {
            "rewrite" => fs::write(&path, "three").expect("the program is rewritten"),
            "modified" => set_later(&path),
            "remove" => fs::remove_file(&path).expect("the program is removed"),
            _ => {}
        }
        let expected = matches!(step, "rewrite" | "modified");
        assert_eq!(
            build_changed(Some(&start), build_key(&path).as_ref()),
            expected,
            "{step}"
        );
    }
}

/// Proves a missing path and a folder give no build key.
///
/// Covers: rust-watch/build-key-of-no-file
#[test]
fn build_key_of_no_file() {
    let root = scratch("build-no-file");
    let folder = root.join("folder");
    fs::create_dir_all(&folder).expect("the folder is created");
    let program = root.join("osq");
    fs::write(&program, "one").expect("the program is written");
    let key = build_key(&program).expect("the file gives a key");
    assert_eq!(build_key(&root.join("missing")), None, "a missing path");
    assert_eq!(build_key(&folder), None, "a folder");
    assert!(!build_changed(None, Some(&key)), "no start, no new build");
}
