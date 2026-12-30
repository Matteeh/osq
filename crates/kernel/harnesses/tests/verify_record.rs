//! Recorded verify tests: a record appears while the shell runs and is gone after.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use osq_kernel_harnesses::{VerifyRequest, run_verify, run_verify_recorded};
use serde_json::Value;

/// The grace every request gives a process after it exits or a timeout stops it.
const GRACE: Duration = Duration::from_millis(300);

/// A counter that keeps each test's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("verify_record")
        .join(format!("{name}-{number}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// Reads a process's start ticks, field 22, from the kernel table.
fn start_ticks(pid: u32) -> u64 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("the pid has a stat file");
    let mut fields = stat
        .rsplit_once(')')
        .expect("a stat file has a command field")
        .1
        .split_whitespace();
    fields.next().expect("a stat file has a state field");
    fields.next().expect("a stat file has a parent field");
    fields
        .nth(17)
        .expect("a stat file has a start field")
        .parse()
        .expect("the start field is a number")
}

/// Builds a request for one command in a fresh, canonical folder.
fn request(command: &str, folder: &Path, extra_env: BTreeMap<String, String>) -> VerifyRequest {
    VerifyRequest {
        command: command.to_owned(),
        cwd: fs::canonicalize(folder).expect("the folder has a canonical path"),
        source_env: BTreeMap::new(),
        configured_env: Vec::new(),
        agent_env: Vec::new(),
        change: None,
        diff: None,
        extra_env,
        timeout: None,
        kill_grace: GRACE,
    }
}

/// Proves a recorded verify writes the shell's record and removes it at the end.
///
/// Covers: rust-harnesses/verify-record-while-running
#[test]
fn verify_record_while_running() {
    let folder = temporary_folder("running");
    let record = folder.join("record.json");
    let request = request(
        "i=0; while [ $i -lt 100 ] && [ ! -s \"$RECORD\" ]; do sleep 0.1; i=$((i+1)); done; cat \"$RECORD\"",
        &folder,
        BTreeMap::from([("RECORD".to_owned(), record.to_string_lossy().into_owned())]),
    );
    let outcome = run_verify_recorded(&request, &record).expect("the recorded command starts");
    assert_eq!(0, outcome.exit_code);
    let value: Value =
        serde_json::from_str(outcome.output.trim()).expect("the output is one JSON object");
    let object = value.as_object().expect("the output is a JSON object");
    let pid = object
        .get("pid")
        .and_then(Value::as_u64)
        .expect("the record names a pid");
    let group = object
        .get("pgid")
        .and_then(Value::as_u64)
        .expect("the record names a group");
    assert_eq!(pid, group);
    let ticks = object
        .get("startTicks")
        .and_then(Value::as_u64)
        .expect("the record names numeric start ticks");
    assert!(
        ticks >= start_ticks(std::process::id()),
        "the shell started after the test process"
    );
    assert!(!record.exists(), "the record is removed after the run");
}

/// Proves a plain verify writes no record.
///
/// Covers: rust-harnesses/verify-without-a-record
#[test]
fn verify_without_a_record() {
    let folder = temporary_folder("plain");
    let outcome = run_verify(&request("echo ok", &folder, BTreeMap::new()))
        .expect("the plain command starts");
    assert_eq!("ok\n", outcome.output);
    assert_eq!(
        0,
        fs::read_dir(&folder).expect("the folder is read").count(),
        "the folder holds no file"
    );
}
