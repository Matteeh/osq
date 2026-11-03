//! Proves the inbox's stray-processes item in text and JSON.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use osq_core::{Feature, Invocation};
use osq_feature_inbox::InboxFeature;

/// The worktree root the scenario sets.
const WORKTREE_ROOT: &str = "/w";

/// The uptime that makes every fake process 9000 seconds old.
const UPTIME: &str = "9000.00 0.00\n";

/// The environment variable that tells the nested test its scratch root.
const ENV_CHILD_ROOT: &str = "OSQ_INBOX_STRAY_CHILD_ROOT";

/// The environment variable that tells the nested test its process's folder.
const ENV_CHILD_CWD: &str = "OSQ_INBOX_STRAY_CHILD_CWD";

/// One fake process to write into the scenario's process table.
struct Process {
    /// The process id.
    pid: u64,
    /// The folder the process runs in.
    cwd: &'static str,
    /// The command line, parts separated by spaces.
    command: &'static str,
}

/// One row of the "Inbox stray item" table.
struct Row {
    /// The row's scratch folder name.
    name: &'static str,
    /// Whether the fake process table has an `uptime` file.
    uptime: bool,
    /// The processes the fake process table holds.
    processes: &'static [Process],
    /// The inbox text the row expects.
    text: &'static str,
    /// The stray count the JSON item holds, or `None` for no item.
    count: Option<usize>,
}

/// Every row of the "Inbox stray item" table.
const ROWS: &[Row] = &[
    Row {
        name: "none",
        uptime: true,
        processes: &[],
        text: "Inbox empty.\n",
        count: None,
    },
    Row {
        name: "one",
        uptime: true,
        processes: &[Process {
            pid: 9,
            cwd: "/w/1",
            command: "sleep 9",
        }],
        text: "Needs you\n  strays: 1 stray process — osq doctor\nRunning\n  (none)\nLanded since last look\n  (none)\n",
        count: Some(1),
    },
    Row {
        name: "two",
        uptime: true,
        processes: &[
            Process {
                pid: 9,
                cwd: "/w/1",
                command: "sleep 9",
            },
            Process {
                pid: 12,
                cwd: "/w/2",
                command: "sleep 12",
            },
        ],
        text: "Needs you\n  strays: 2 stray processes — osq doctor\nRunning\n  (none)\nLanded since last look\n  (none)\n",
        count: Some(2),
    },
    Row {
        name: "no-uptime",
        uptime: false,
        processes: &[Process {
            pid: 9,
            cwd: "/w/1",
            command: "sleep 9",
        }],
        text: "Inbox empty.\n",
        count: None,
    },
];

/// A fresh scratch folder under `CARGO_TARGET_TMPDIR`, named after the row and kind.
fn scratch(kind: &str, name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("inbox_strays")
        .join(name)
        .join(kind);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("the scratch folder is created");
    path
}

/// Writes one fake pid folder as rust-harnesses "Reading a process table" lays it out.
fn write_process(proc_root: &Path, pid: u64, cwd: &str, command_line: &str) {
    let folder = proc_root.join(pid.to_string());
    fs::create_dir_all(&folder).expect("the fake process folder is created");
    let stat = format!("{pid} (sh) S 1 0 0 0 -1 4194304 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0");
    fs::write(folder.join("stat"), stat).expect("the fake process stat is written");
    let mut command = Vec::new();
    for (index, part) in command_line.split(' ').enumerate() {
        if index > 0 {
            command.push(0);
        }
        command.extend_from_slice(part.as_bytes());
    }
    command.push(0);
    fs::write(folder.join("cmdline"), command).expect("the fake process command line is written");
    fs::write(
        folder.join("status"),
        "Name:\tsh\nSigIgn:\t0000000000000000\n",
    )
    .expect("the fake process status is written");
    symlink(cwd, folder.join("cwd")).expect("the fake process working folder is linked");
}

/// Writes the scenario's project and returns its root and fake process folder.
fn project(row: &Row) -> (PathBuf, PathBuf) {
    let root = scratch("project", row.name);
    let proc_root = scratch("proc", row.name);
    fs::write(
        root.join("osq.toml"),
        format!("[vcs]\nworktreeRoot = \"{WORKTREE_ROOT}\"\n\n[timeouts]\nstaleLockSeconds = 1\n"),
    )
    .expect("the scenario config is written");
    if row.uptime {
        fs::write(proc_root.join("uptime"), UPTIME).expect("the fake process uptime is written");
    }
    for process in row.processes {
        write_process(&proc_root, process.pid, process.cwd, process.command);
    }
    (root, proc_root)
}

/// Runs the inbox on the scenario's project.
fn run(root: &Path, proc_root: &Path, json: bool) -> String {
    let args = if json {
        vec![String::from("--json")]
    } else {
        Vec::new()
    };
    InboxFeature::at(0)
        .with_home(root.join("home"))
        .with_proc_root(proc_root)
        .run(&Invocation::new(root, "inbox", args))
        .expect("inbox succeeds")
        .text
}

/// The needsYou array a row's JSON expects.
fn needs_you(count: Option<usize>) -> serde_json::Value {
    match count {
        None => serde_json::json!([]),
        Some(count) => serde_json::json!([{
            "kind": "stray-processes",
            "change": null,
            "task": null,
            "command": "osq doctor",
            "strayProcesses": {"count": count}
        }]),
    }
}

/// Proves every row of the "Inbox stray item" table in text and JSON.
///
/// Covers: rust-inbox/inbox-stray-item
#[test]
fn inbox_stray_item() {
    for row in ROWS {
        let (root, proc_root) = project(row);
        assert_eq!(run(&root, &proc_root, false), row.text, "{}", row.name);
        let output: serde_json::Value =
            serde_json::from_str(&run(&root, &proc_root, true)).expect("the inbox JSON parses");
        assert_eq!(output["needsYou"], needs_you(row.count), "{}", row.name);
    }
}

/// Runs this test binary's nested temporary-folder test with one `TMPDIR`.
fn run_nested(root: &Path, cwd: &str, tmpdir: &str) -> Output {
    Command::new(std::env::current_exe().expect("the test binary has a path"))
        .arg("--exact")
        .arg("temp_dir_child")
        .env(ENV_CHILD_ROOT, root)
        .env(ENV_CHILD_CWD, cwd)
        .env("TMPDIR", tmpdir)
        .output()
        .expect("the nested test starts")
}

/// Asserts a nested test run succeeded, showing both streams when it did not.
fn assert_nested(output: &Output) {
    assert!(
        output.status.success(),
        "nested test: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Proves `TMPDIR` and its empty fallback decide which temporary folders are osq's.
#[test]
fn temp_dir_names_the_temporary_folder() {
    let root = scratch("project", "temp-dir");
    fs::write(
        root.join("osq.toml"),
        format!("[vcs]\nworktreeRoot = \"{WORKTREE_ROOT}\"\n\n[timeouts]\nstaleLockSeconds = 1\n"),
    )
    .expect("the scenario config is written");
    fs::create_dir_all(root.join("home")).expect("the scratch home is created");
    let temp = scratch("temp", "temp-dir");
    let temporary = temp.join("osq-run-x").join("sub");
    assert_nested(&run_nested(
        &root,
        temporary
            .to_str()
            .expect("the temporary folder path is UTF-8"),
        temp.to_str()
            .expect("the scratch temporary folder path is UTF-8"),
    ));
    let fallback = format!("/tmp/osq-inbox-stray-{}", std::process::id());
    assert_nested(&run_nested(&root, &fallback, ""));
}

/// Runs the inbox in the nested process's controlled environment.
#[test]
fn temp_dir_child() {
    let Some(root) = std::env::var_os(ENV_CHILD_ROOT).map(PathBuf::from) else {
        return;
    };
    let cwd = std::env::var(ENV_CHILD_CWD).expect("the child folder is set");
    let proc_root = root.join("proc");
    let _ = fs::remove_dir_all(&proc_root);
    fs::create_dir_all(&proc_root).expect("the fake process root is created");
    fs::write(proc_root.join("uptime"), UPTIME).expect("the fake process uptime is written");
    write_process(&proc_root, 9, &cwd, "sleep 9");
    let output = run(&root, &proc_root, false);
    assert!(
        output.contains("strays: 1 stray process"),
        "the temporary child is a stray: {output}"
    );
}
