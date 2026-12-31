//! Proves task holds, working files, logs and state paths of a change.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{ChangeState, StateRecord, TaskHold, TaskHolder, is_state_path};

/// A fresh scratch folder for one test row.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("task_holds")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the scratch folder");
    folder
}

/// Writes a file with text, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(
        path.parent()
            .expect("get the fixture file's parent directory"),
    )
    .expect("create the fixture file's parent directory");
    fs::write(path, text).expect("write the fixture file");
}

/// The names in `folder`, or none when it cannot be read.
fn folder_names(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

/// A pid above the highest one Linux gives.
const GONE_PID: u32 = 4_194_305;

/// One row of the "A task held once" table.
struct HoldRow {
    /// The row's label.
    name: &'static str,
    /// The pid the record names, or none when there is no record.
    record_pid: Option<u32>,
    /// Whether the task's output file exists.
    output: bool,
    /// Whether the record can be adopted.
    can_adopt: bool,
    /// What holding the task gives.
    hold: TaskHold,
    /// The holder afterwards' pid.
    holder_pid: u32,
    /// The holder afterwards' start time.
    holder_started: i64,
}

/// Every row of the "A task held once" table, in its order.
fn hold_rows(me: u32) -> [HoldRow; 5] {
    [
        HoldRow {
            name: "this process",
            record_pid: Some(me),
            output: true,
            can_adopt: true,
            hold: TaskHold::Adopted(5),
            holder_pid: me,
            holder_started: 7,
        },
        HoldRow {
            name: "no running process",
            record_pid: Some(GONE_PID),
            output: true,
            can_adopt: true,
            hold: TaskHold::Adopted(5),
            holder_pid: me,
            holder_started: 7,
        },
        HoldRow {
            name: "no running process without output",
            record_pid: Some(GONE_PID),
            output: false,
            can_adopt: false,
            hold: TaskHold::Busy,
            holder_pid: GONE_PID,
            holder_started: 5,
        },
        HoldRow {
            name: "process 1",
            record_pid: Some(1),
            output: true,
            can_adopt: false,
            hold: TaskHold::Busy,
            holder_pid: 1,
            holder_started: 5,
        },
        HoldRow {
            name: "no record",
            record_pid: None,
            output: false,
            can_adopt: false,
            hold: TaskHold::Fresh,
            holder_pid: me,
            holder_started: 7,
        },
    ]
}

/// Proves a task is held once, adopted only when possible, and released.
///
/// Covers: rust-storage/a-task-held-once
#[test]
fn a_task_held_once() {
    let me = std::process::id();
    for (index, row) in hold_rows(me).iter().enumerate() {
        check_hold_row(index, row);
    }

    let long = "a".repeat(300);
    let change = scratch("hold_long_name");
    let result = ChangeState::at(&change).hold_task(&long, 7);
    assert!(result.is_err(), "a 300 character task name is refused");

    #[cfg(unix)]
    rename_failure_is_busy();
}

/// Proves one row of the "A task held once" table.
fn check_hold_row(index: usize, row: &HoldRow) {
    let change = scratch(&format!("hold_{index}"));
    let state = ChangeState::at(&change);
    if let Some(pid) = row.record_pid {
        write(
            &change.join(".run/running/2.pid"),
            &format!("{{\"pid\":{pid},\"startedAt\":5}}"),
        );
    }
    if row.output {
        write(&change.join(".run/output/2.jsonl"), "");
    }
    assert_eq!(
        state.can_adopt_task("2"),
        row.can_adopt,
        "{} can adopt",
        row.name
    );
    assert_eq!(
        state.hold_task("2", 7).expect("hold the task"),
        row.hold,
        "{} hold",
        row.name
    );
    assert_eq!(
        state.task_holder("2"),
        Some(TaskHolder {
            pid: row.holder_pid,
            started_at: row.holder_started,
        }),
        "{} holder after",
        row.name
    );
    assert_eq!(
        state.read(StateRecord::Running("2")),
        Some(format!(
            "{{\"pid\":{},\"startedAt\":{}}}",
            row.holder_pid, row.holder_started
        )),
        "{} record text",
        row.name
    );
    assert!(
        folder_names(&change.join(".run/running"))
            .iter()
            .all(|name| !name.ends_with(".adopting")),
        "{} leaves no adopting file",
        row.name
    );
    state.release_task("2");
    assert!(
        !state.has(StateRecord::Running("2")),
        "{} released",
        row.name
    );
    state.release_task("2");
    assert!(
        !state.has(StateRecord::Running("2")),
        "{} released twice",
        row.name
    );
}

/// Proves a lock whose rename fails is busy and keeps its record.
#[cfg(unix)]
fn rename_failure_is_busy() {
    let change = scratch("hold_rename_failure");
    let state = ChangeState::at(&change);
    write(
        &change.join(".run/running/2.pid"),
        &format!("{{\"pid\":{GONE_PID},\"startedAt\":5}}"),
    );
    write(&change.join(".run/output/2.jsonl"), "");
    let running = change.join(".run/running");
    let writable = fs::metadata(&running).expect("the running folder reads");
    let mut read_only = writable.permissions();
    read_only.set_mode(0o500);
    fs::set_permissions(&running, read_only).expect("the running folder is read only");
    let result = state.hold_task("2", 7);
    fs::set_permissions(&running, writable.permissions()).expect("the running folder is writable");
    assert_eq!(
        result.expect("a failed rename is busy"),
        TaskHold::Busy,
        "the rename failure"
    );
    assert_eq!(
        state.task_holder("2"),
        Some(TaskHolder {
            pid: GONE_PID,
            started_at: 5,
        }),
        "the rename failure keeps the record"
    );
}

/// Proves only well-formed running records give a holder.
///
/// Covers: rust-storage/holders-that-read
#[test]
fn holders_that_read() {
    let holder = Some(TaskHolder {
        pid: 12,
        started_at: 34,
    });
    let rows: [(&str, Option<TaskHolder>); 7] = [
        ("{\"pid\":12,\"startedAt\":34}", holder),
        (" { \"startedAt\": 34, \"pid\": 12, \"x\": 1 }\n", holder),
        ("{\"pid\":12}", None),
        ("{\"startedAt\":34}", None),
        ("{\"pid\":\"12\",\"startedAt\":34}", None),
        ("12", None),
        ("", None),
    ];
    let change = scratch("holders_that_read");
    let state = ChangeState::at(&change);
    for (index, (text, expected)) in rows.iter().enumerate() {
        fs::create_dir_all(change.join(".run/running")).expect("create the running folder");
        fs::write(change.join(".run/running/2.pid"), text).expect("write the running record");
        assert_eq!(state.task_holder("2"), *expected, "row {index}");
        assert_eq!(
            state.hold_task("2", 7).expect("hold the task"),
            TaskHold::Busy,
            "row {index} hold"
        );
    }
    let extra = [
        "{\"pid\":12,\"startedAt\":34",
        "{\"pid\":12 \"startedAt\":34}",
        "{\"pid\":12,\"startedAt\":34,\"x\":1}",
    ];
    for text in extra {
        fs::write(change.join(".run/running/2.pid"), text).expect("write the running record");
        let expected = if text.ends_with("\"x\":1}") {
            holder
        } else {
            None
        };
        assert_eq!(state.task_holder("2"), expected, "text {text:?}");
    }
}

/// Proves running task names and the pid older records name.
///
/// Covers: rust-storage/tasks-that-run
#[test]
fn tasks_that_run() {
    let change = scratch("tasks_that_run");
    let state = ChangeState::at(&change);
    assert_eq!(state.running_tasks(), Vec::<String>::new());
    let rows: [(&str, &str, Option<i64>); 4] = [
        ("1", "{\"pid\":12}", Some(12)),
        ("10", "{\"pid\":-1,\"startedAt\":5}", Some(-1)),
        ("2", "{\"startedAt\":5}", None),
        ("3", "text", None),
    ];
    for (task, text, _) in rows {
        write(&change.join(format!(".run/running/{task}.pid")), text);
    }
    write(&change.join(".run/running/2.process.json"), "{}");
    assert_eq!(
        state.running_tasks(),
        vec![
            String::from("1"),
            String::from("10"),
            String::from("2"),
            String::from("3"),
        ]
    );
    for (task, text, pid) in rows {
        assert_eq!(state.task_pid(task), pid, "task {task} text {text:?}");
    }
    assert_eq!(state.task_pid("4"), None);
}

/// Proves where a run's working files are and that asking creates nothing.
///
/// Covers: rust-storage/working-files-of-a-run
#[test]
fn working_files_of_a_run() {
    let change = Path::new("changes/001-a");
    let state = ChangeState::at(change);
    assert_eq!(state.log_folder(), change.join(".run/logs"));
    assert_eq!(state.output_folder(), change.join(".run/output"));
    assert_eq!(
        state.process_record("2.verify"),
        change.join(".run/running/2.verify.process.json")
    );

    let untouched = scratch("working_files_create_nothing");
    let state = ChangeState::at(&untouched);
    assert_eq!(state.log_folder(), untouched.join(".run/logs"));
    assert_eq!(state.output_folder(), untouched.join(".run/output"));
    assert_eq!(
        state.process_record("2.verify"),
        untouched.join(".run/running/2.verify.process.json")
    );
    assert!(
        !untouched.join(".run").exists(),
        "working file places must create nothing"
    );
}

/// Proves logs count up and keep the first `.gitignore`.
///
/// Covers: rust-storage/logs-that-count-up
#[test]
fn logs_that_count_up() {
    let change = scratch("logs_that_count_up");
    let state = ChangeState::at(&change);
    let logs = change.join(".run/logs");

    assert_eq!(
        state.write_log("2", "first").expect("write the first log"),
        ".run/logs/2-1.log"
    );
    assert_eq!(
        fs::read_to_string(logs.join("2-1.log")).expect("read the first log"),
        "first"
    );
    assert_eq!(
        fs::read_to_string(logs.join(".gitignore")).expect("read the gitignore"),
        "*\n"
    );

    assert_eq!(
        state
            .write_log("change", "change output")
            .expect("write the change log"),
        ".run/logs/change-1.log"
    );
    assert_eq!(
        fs::read_to_string(logs.join("change-1.log")).expect("read the change log"),
        "change output"
    );

    for name in ["2-x.log", "2-.log", "2-5.txt", "12-1.log"] {
        write(&logs.join(name), "old");
    }
    fs::create_dir_all(logs.join("2-9.log")).expect("create the log-named folder");

    assert_eq!(
        state
            .write_log("2", "second")
            .expect("write the second log"),
        ".run/logs/2-2.log"
    );
    assert_eq!(
        fs::read_to_string(logs.join("2-2.log")).expect("read the second log"),
        "second"
    );

    fs::write(logs.join(".gitignore"), "mine").expect("write a custom gitignore");
    assert_eq!(
        state.write_log("2", "third").expect("write the third log"),
        ".run/logs/2-3.log"
    );
    assert_eq!(
        fs::read_to_string(logs.join("2-3.log")).expect("read the third log"),
        "third"
    );
    assert_eq!(
        fs::read_to_string(logs.join(".gitignore")).expect("read the custom gitignore"),
        "mine"
    );
    for (name, output) in [
        ("2-1.log", "first"),
        ("2-2.log", "second"),
        ("2-3.log", "third"),
    ] {
        assert_eq!(
            fs::read_to_string(logs.join(name)).expect("read the log"),
            output,
            "{name}"
        );
    }
}

/// One row of the "State paths of a change" table.
struct StatePathRow {
    /// The row's path.
    path: &'static str,
    /// Whether the path is osq state.
    state: bool,
}

/// Proves which paths of a change folder are osq state.
///
/// Covers: rust-storage/state-paths-of-a-change
#[test]
fn state_paths_of_a_change() {
    let rows = [
        StatePathRow {
            path: ".run",
            state: true,
        },
        StatePathRow {
            path: ".run/approved",
            state: true,
        },
        StatePathRow {
            path: ".run/events/1.jsonl",
            state: true,
        },
        StatePathRow {
            path: "proposal.md",
            state: false,
        },
        StatePathRow {
            path: "adr/.run/notes.md",
            state: false,
        },
        StatePathRow {
            path: ".running",
            state: false,
        },
        StatePathRow {
            path: "",
            state: false,
        },
    ];
    for row in rows {
        assert_eq!(
            is_state_path(row.path),
            row.state,
            "is_state_path({:?})",
            row.path
        );
    }
}
