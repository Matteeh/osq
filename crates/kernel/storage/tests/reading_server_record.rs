//! Proves reading the server record of a project's watch state folder.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{ServerRecord, read_server_record, watch_state_dir};

/// A fresh temporary folder for one row, named after the row.
fn temp_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("reading_server_record")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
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

/// Reads the server record of a fresh project with `server.json` as `text`, or
/// missing when `text` is none.
fn read_row(name: &str, text: Option<&str>) -> Option<ServerRecord> {
    let project = temp_folder(&format!("{name}_project"));
    let home = temp_folder(&format!("{name}_home"));
    fs::create_dir_all(&project).expect("create the fixture project directory");
    fs::create_dir_all(&home).expect("create the fixture home directory");
    if let Some(text) = text {
        let dir = watch_state_dir(&project, &home);
        write(&dir.join("server.json"), text);
    }
    read_server_record(&project, &home)
}

/// Proves every row of "Live and dead server records".
///
/// Covers: rust-storage/live-and-dead-server-records
#[test]
fn live_and_dead_server_records() {
    let live = u64::from(std::process::id());
    let record = ServerRecord {
        pid: live,
        log: String::from("l"),
        url: String::from("u"),
    };
    let rows: [(&str, Option<String>, Option<ServerRecord>); 12] = [
        ("missing", None, None),
        ("list", Some(String::from("[]")), None),
        (
            "live",
            Some(format!(
                r#"{{"pid":{live},"startedAt":"s","log":"l","url":"u"}}"#
            )),
            Some(record.clone()),
        ),
        (
            "zero_pid",
            Some(r#"{"pid":0,"startedAt":"s","log":"l","url":"u"}"#.to_owned()),
            None,
        ),
        (
            "huge_pid",
            Some(r#"{"pid":4294967295,"startedAt":"s","log":"l","url":"u"}"#.to_owned()),
            None,
        ),
        (
            "text_pid",
            Some(format!(
                r#"{{"pid":"{live}","startedAt":"s","log":"l","url":"u"}}"#
            )),
            None,
        ),
        (
            "no_started",
            Some(format!(r#"{{"pid":{live},"log":"l","url":"u"}}"#)),
            None,
        ),
        (
            "no_log",
            Some(format!(r#"{{"pid":{live},"startedAt":"s","url":"u"}}"#)),
            None,
        ),
        (
            "no_url",
            Some(format!(r#"{{"pid":{live},"startedAt":"s","log":"l"}}"#)),
            None,
        ),
        (
            "number_started",
            Some(format!(
                r#"{{"pid":{live},"startedAt":5,"log":"l","url":"u"}}"#
            )),
            None,
        ),
        (
            "number_log",
            Some(format!(
                r#"{{"pid":{live},"startedAt":"s","log":5,"url":"u"}}"#
            )),
            None,
        ),
        (
            "number_url",
            Some(format!(
                r#"{{"pid":{live},"startedAt":"s","log":"l","url":5}}"#
            )),
            None,
        ),
    ];
    for (name, text, expected) in rows {
        assert_eq!(read_row(name, text.as_deref()), expected, "row {name}");
    }
}
