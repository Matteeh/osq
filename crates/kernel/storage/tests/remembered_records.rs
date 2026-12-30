//! Proves every remembered record reader sees a file's change.

use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use osq_kernel_storage::{
    DependencyPair, read_change_fixes, read_change_times, read_dependencies_added,
    read_latest_validation, read_now_facts, read_result_disclosures, read_stream_activity,
    read_task_history, read_task_sizes,
};

/// How long the test waits so every memo trusts the files' change time.
const SETTLE: Duration = Duration::from_millis(2100);

/// A fresh change folder under `CARGO_TARGET_TMPDIR`.
fn scratch(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("remembered_records")
        .join(test);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the scratch change folder is created");
    folder
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent")).expect("the parent is made");
    fs::write(path, text).expect("the file is written");
}

/// Writes one done marker whose text length is the same for both manual flags.
fn done_text(manual: bool) -> &'static str {
    if manual {
        "---\nmanual: true\n---\n\n"
    } else {
        "---\nmanual: false\n---\n"
    }
}

/// Writes the whole change folder with values holding `digit`.
fn write_folder(folder: &Path, digit: &str, manual: bool) {
    let stream = format!(
        r#"{{"type":"measures","timestamp":"2026-10-01T10:00:00.000Z","data":{{"phase":"start","scopeFiles":{digit}}}}}
{{"type":"tokens","timestamp":"2026-10-01T10:00:01.000Z","data":{{"cost":{digit}}}}}
{{"type":"dependencies_added","timestamp":"2026-10-01T10:00:02.000Z","data":{{"added":[{{"file":"Cargo.toml","name":"pkg{digit}"}}]}}}}
{{"type":"dead","timestamp":"2026-10-01T10:00:03.000Z","data":{{"reason":"d{digit}"}}}}
"#
    );
    write(&folder.join(".run/events/1.jsonl"), &stream);
    let change = format!(
        r#"{{"type":"validator_ran","timestamp":"2026-10-01T10:20:00.000Z","data":{{"outcome":"run{digit}","findings":[]}}}}
{{"type":"archived","timestamp":"2026-10-01T10:30:00.00{digit}Z","data":{{}}}}
"#
    );
    write(&folder.join(".run/events/change.jsonl"), &change);
    write(
        &folder.join("tasks/1.md"),
        &format!("---\ntitle: Task {digit}\n---\n\n## Acceptance\n\n- [ ] Item {digit}\n"),
    );
    write(
        &folder.join("proposal.md"),
        &format!("---\nfixes: [{digit}]\n---\n"),
    );
    write(
        &folder.join(".run/results/1.md"),
        &format!("## Deviated\nValue {digit}\n"),
    );
    write(&folder.join(".run/done/1"), done_text(manual));
}

/// Asserts every reader of the "Remembered records" table gives the values.
fn assert_readers(folder: &Path, digit: &str, manual: bool) {
    let number: f64 = digit.parse().expect("the digit is a number");

    let history = read_task_history(folder, "1");
    assert_eq!(history.dead_reasons, vec![format!("d{digit}")]);
    assert_eq!(history.costs, vec![number]);

    let sizes = read_task_sizes(folder);
    assert_eq!(sizes.len(), 1);
    assert_eq!(sizes[0].title, format!("Task {digit}"));
    assert_eq!(sizes[0].acceptance_lines, 1);
    assert_eq!(sizes[0].scope_files, number);

    let activities = read_stream_activity(folder);
    let stream = activities
        .iter()
        .find(|activity| activity.stream == "1")
        .expect("the task stream is read");
    assert_eq!(stream.costs, vec![number]);

    let dependencies = read_dependencies_added(folder);
    assert_eq!(
        dependencies,
        vec![DependencyPair {
            file: String::from("Cargo.toml"),
            name: format!("pkg{digit}"),
        }]
    );

    let validation = read_latest_validation(folder).expect("the validator run is read");
    assert_eq!(validation.outcome, format!("run{digit}"));

    let times = read_change_times(folder);
    assert_eq!(
        times.archived,
        Some(format!("2026-10-01T10:30:00.00{digit}Z"))
    );

    let fixes = read_change_fixes(folder);
    assert_eq!(fixes, vec![format!("00{digit}")]);

    let disclosures = read_result_disclosures(folder);
    assert_eq!(disclosures.len(), 1);
    assert_eq!(disclosures[0].deviated, Some(format!("Value {digit}")));

    let facts = read_now_facts(folder);
    let task = facts
        .tasks
        .iter()
        .find(|task| task.id == "1")
        .expect("task 1 is read");
    assert_eq!(task.manual, manual);
}

/// Proves "A change seen by every reader".
///
/// Covers: rust-storage/a-change-seen-by-every-reader
#[test]
fn a_change_seen_by_every_reader() {
    let folder = scratch("a_change_seen_by_every_reader");
    write_folder(&folder, "1", true);
    thread::sleep(SETTLE);
    assert_readers(&folder, "1", true);
    assert_readers(&folder, "1", true);
    write_folder(&folder, "2", false);
    assert_readers(&folder, "2", false);
}
