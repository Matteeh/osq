//! Proves which processes count as strays and how a lineage protects them.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use osq_kernel_harnesses::{ProcessEntry, ProcessTable, Stray, StrayRules, find_strays};

/// One row of the "Which processes are strays" table.
#[derive(Debug)]
struct Row {
    /// The row process's pid.
    pid: u64,
    /// The row process's parent pid.
    ppid: u64,
    /// The row process's age.
    age: u64,
    /// The row process's working folder.
    cwd: &'static str,
    /// Whether the table says the process is a stray.
    stray: bool,
}

/// The rows of the "Which processes are strays" table, in table order.
const ROWS: &[Row] = &[
    Row {
        pid: 20,
        ppid: 1,
        age: 2700,
        cwd: "/h/.osq/worktrees/001-a",
        stray: true,
    },
    Row {
        pid: 20,
        ppid: 1,
        age: 9000,
        cwd: "/p/target/tmp/verify_command/term-3",
        stray: true,
    },
    Row {
        pid: 20,
        ppid: 1,
        age: 9000,
        cwd: "/p/openspec/changes/002-b",
        stray: true,
    },
    Row {
        pid: 20,
        ppid: 1,
        age: 9000,
        cwd: "/tmp/osq-run-x/sub",
        stray: true,
    },
    Row {
        pid: 20,
        ppid: 1,
        age: 2699,
        cwd: "/h/.osq/worktrees/001-a",
        stray: false,
    },
    Row {
        pid: 20,
        ppid: 10,
        age: 9000,
        cwd: "/h/.osq/worktrees/001-a",
        stray: false,
    },
    Row {
        pid: 10,
        ppid: 1,
        age: 9000,
        cwd: "/h/.osq/worktrees/001-a",
        stray: false,
    },
    Row {
        pid: 20,
        ppid: 1,
        age: 9000,
        cwd: "/p",
        stray: false,
    },
    Row {
        pid: 20,
        ppid: 1,
        age: 9000,
        cwd: "/p/src",
        stray: false,
    },
    Row {
        pid: 20,
        ppid: 1,
        age: 9000,
        cwd: "/tmp/other",
        stray: false,
    },
    Row {
        pid: 20,
        ppid: 1,
        age: 9000,
        cwd: "/tmp",
        stray: false,
    },
    Row {
        pid: 20,
        ppid: 1,
        age: 9000,
        cwd: "/h/.osq/worktrees-old",
        stray: false,
    },
];

/// Builds a process entry with a plain command that does not ignore TERM.
fn entry(pid: u64, parent: u64, age: u64, cwd: &str) -> ProcessEntry {
    ProcessEntry {
        pid,
        ppid: parent,
        age_seconds: age,
        cwd: PathBuf::from(cwd),
        command: String::from("cmd"),
        ignores_term: false,
    }
}

/// Builds a table around one row, with the recorded pid 10 beside it.
fn table_for(row: &Row) -> ProcessTable {
    let mut processes = if row.pid == 10 {
        Vec::new()
    } else {
        vec![ProcessEntry {
            pid: 10,
            ppid: 1,
            age_seconds: 9000,
            cwd: PathBuf::from("/p"),
            command: String::from("osq"),
            ignores_term: false,
        }]
    };
    processes.push(entry(row.pid, row.ppid, row.age, row.cwd));
    processes.sort_by_key(|process| process.pid);
    ProcessTable {
        uptime_seconds: 10_000.0,
        processes,
    }
}

/// The rules of the "Which processes are strays" scenario.
fn scenario_rules() -> StrayRules {
    StrayRules::for_project(
        Path::new("/p"),
        Path::new("~/.osq/worktrees"),
        Path::new("/h"),
        Path::new("/tmp"),
        BTreeSet::from([10]),
        2700,
    )
}

/// Proves the "Which processes are strays" scenario.
///
/// Covers: rust-harnesses/which-processes-are-strays
#[test]
fn which_processes_are_strays() {
    let rules = scenario_rules();
    for row in ROWS {
        let expected = if row.stray {
            vec![Stray {
                pid: row.pid,
                age_seconds: row.age,
                cwd: PathBuf::from(row.cwd),
                command: String::from("cmd"),
                ignores_term: false,
            }]
        } else {
            Vec::new()
        };
        assert_eq!(
            find_strays(&table_for(row), &rules),
            expected,
            "row {row:?}"
        );
    }
}

/// Proves the "A stray's child and a task's grandchild" scenario.
///
/// Covers: rust-harnesses/a-stray-s-child-and-a-task-s-grandchild
#[test]
fn a_stray_s_child_and_a_task_s_grandchild() {
    let table = ProcessTable {
        uptime_seconds: 10_000.0,
        processes: vec![
            entry(10, 1, 9000, "/p"),
            entry(30, 10, 9000, "/p/target/tmp/a"),
            entry(31, 30, 9000, "/p/target/tmp/a"),
            entry(40, 1, 9000, "/p/target/tmp/b"),
            entry(41, 40, 9000, "/p/target/tmp/b"),
        ],
    };

    let actual = find_strays(&table, &scenario_rules());
    let pids = actual.iter().map(|stray| stray.pid).collect::<Vec<_>>();
    assert_eq!(pids, vec![40, 41]);
}

/// Proves a relative worktree root joins the project and an absolute one stays.
///
/// Covers: rust-harnesses/which-processes-are-strays
#[test]
fn worktree_root_forms() {
    let relative = StrayRules::for_project(
        Path::new("/p"),
        Path::new(".osq/worktrees"),
        Path::new("/h"),
        Path::new("/tmp"),
        BTreeSet::new(),
        1,
    );
    let table = ProcessTable {
        uptime_seconds: 10.0,
        processes: vec![entry(20, 1, 10, "/p/.osq/worktrees/001-a")],
    };
    assert_eq!(find_strays(&table, &relative).len(), 1);

    let absolute = StrayRules::for_project(
        Path::new("/p"),
        Path::new("/w"),
        Path::new("/h"),
        Path::new("/tmp"),
        BTreeSet::new(),
        1,
    );
    let table = ProcessTable {
        uptime_seconds: 10.0,
        processes: vec![entry(20, 1, 10, "/w/001-a")],
    };
    assert_eq!(find_strays(&table, &absolute).len(), 1);
}

/// Proves a missing parent, a cycle and pid one end the ancestor walk.
///
/// Covers: rust-harnesses/a-stray-s-child-and-a-task-s-grandchild
#[test]
fn lineage_walk_ends_safely() {
    let table = ProcessTable {
        uptime_seconds: 10_000.0,
        processes: vec![
            entry(41, 42, 9000, "/p/target/tmp/a"),
            entry(42, 41, 9000, "/p/target/tmp/a"),
            entry(50, 99, 9000, "/p/target/tmp/a"),
            entry(60, 1, 9000, "/p/target/tmp/a"),
        ],
    };

    let pids = find_strays(&table, &scenario_rules())
        .iter()
        .map(|stray| stray.pid)
        .collect::<Vec<_>>();
    assert_eq!(pids, vec![41, 42, 50, 60]);
}

/// Proves the ancestor walk stops before checking a pid of one.
///
/// Covers: rust-harnesses/a-stray-s-child-and-a-task-s-grandchild
#[test]
fn pid_one_is_not_a_recorded_ancestor() {
    let rules = StrayRules::for_project(
        Path::new("/p"),
        Path::new("/w"),
        Path::new("/h"),
        Path::new("/tmp"),
        BTreeSet::from([1]),
        1,
    );
    let table = ProcessTable {
        uptime_seconds: 10.0,
        processes: vec![entry(20, 1, 10, "/p/target/tmp/a")],
    };
    assert_eq!(find_strays(&table, &rules).len(), 1);
}
