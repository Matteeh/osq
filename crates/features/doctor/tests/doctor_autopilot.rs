//! Proves doctor's `autopilot` line for every row of "Doctor autopilot lines".

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Feature, FeatureError, Invocation};
use osq_feature_doctor::DoctorFeature;

use support::without_strays;

/// One row of "Doctor autopilot lines".
struct Row {
    /// The row's name and scratch folder.
    name: &'static str,
    /// The row's `osq.toml`, after the mock executor's table.
    config: &'static str,
    /// The expected `autopilot` line, or none.
    line: Option<&'static str>,
}

/// The rows of "Doctor autopilot lines", in table order.
const ROWS: &[Row] = &[
    Row {
        name: "no-autopilot",
        config: "",
        line: None,
    },
    Row {
        name: "autopilot-off",
        config: "[autopilot]\nenabled = false",
        line: None,
    },
    Row {
        name: "no-planner",
        config: "[autopilot]\nenabled = true",
        line: Some(
            "[fail] autopilot: osq.toml names no planner; add a [planner] table with harness and model",
        ),
    },
    Row {
        name: "codex-planner",
        config: "[autopilot]\nenabled = true\n[planner]\nharness = \"codex\"\nmodel = \"m\"",
        line: Some(
            "[fail] autopilot: osq cannot start the [planner] harness codex; name pi, opencode or claude",
        ),
    },
    Row {
        name: "vcs-off",
        config: "[autopilot]\nenabled = true\n[planner]\nharness = \"pi\"\nmodel = \"m\"",
        line: Some("[fail] autopilot: vcs.enabled is off; autopilot plans in git worktrees"),
    },
    Row {
        name: "autopilot-on",
        config: "[autopilot]\nenabled = true\nmaxPlanners = 2\n[planner]\nharness = \"claude\"\nmodel = \"m\"\n\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"",
        line: Some("[ok] autopilot: on, planner claude m, at most 2 planners at once"),
    },
];

/// A fresh scratch folder named after the row, with its old contents removed.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("doctor_autopilot")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// The managed files doctor checks, paired with their test fixture copies.
const MANAGED_FILES: [(&str, &str); 3] = [
    ("AGENTS.md", "agents-block.txt"),
    ("PLANNER.md", "planner-block.txt"),
    (".claude/commands/osq-plan.md", "claude-plan-command.txt"),
];

/// Writes the managed files every doctor root holds.
fn managed_files(root: &Path) {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/managed");
    for (path, fixture) in MANAGED_FILES {
        let text = fs::read_to_string(fixtures.join(fixture)).expect("the managed fixture reads");
        write(&root.join(path), &format!("{text}\n"));
    }
}

/// Makes the scratch root a git repository.
fn git_init(root: &Path) {
    let output = Command::new("git")
        .args(["init", "-q"])
        .current_dir(root)
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git init: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Runs doctor on a root, giving its text and whether it failed.
fn doctor_text(root: &Path) -> (String, bool) {
    match DoctorFeature.run(&Invocation::new(root, "doctor", Vec::new())) {
        Ok(output) => (output.text, false),
        Err(FeatureError::Failed {
            command, message, ..
        }) => {
            assert_eq!("doctor", command);
            (message, true)
        }
        Err(other) => panic!("doctor returned {other:?}"),
    }
}

/// Whether a line is an autopilot line.
fn is_autopilot(line: &str) -> bool {
    line.starts_with("[ok] autopilot:") || line.starts_with("[fail] autopilot:")
}

/// Whether a line is a validator check line.
fn is_validator(line: &str) -> bool {
    line.starts_with("[ok] validator-")
        || line.starts_with("[warn] validator-")
        || line.starts_with("[fail] validator-")
}

/// Builds one row's root with its config and managed files.
fn build(row: &Row) -> PathBuf {
    let root = scratch(row.name);
    git_init(&root);
    write(
        &root.join("osq.toml"),
        &format!("[executor]\nharness = \"mock\"\n{}\n", row.config),
    );
    managed_files(&root);
    root
}

/// Proves every row of "Doctor autopilot lines" in its own git root.
///
/// Covers: rust-doctor/doctor-autopilot-lines
#[test]
fn doctor_autopilot_lines() {
    for row in ROWS {
        let root = build(row);
        let (raw, failed) = doctor_text(&root);
        let cleaned = without_strays(&raw);
        let autopilot: Vec<&str> = cleaned.lines().filter(|line| is_autopilot(line)).collect();
        match row.line {
            Some(expected) => assert_eq!(
                vec![expected],
                autopilot,
                "row {} should print its autopilot line once",
                row.name
            ),
            None => assert_eq!(
                Vec::<&str>::new(),
                autopilot,
                "row {} should print no autopilot line",
                row.name
            ),
        }
        let should_fail = row.line.is_some_and(|line| line.starts_with("[fail] "));
        assert_eq!(
            should_fail, failed,
            "row {} failure should be {should_fail}",
            row.name
        );
        let lines: Vec<&str> = raw.lines().collect();
        if let Some(index) = lines.iter().position(|line| is_autopilot(line)) {
            for (line_index, line) in lines.iter().enumerate() {
                if is_validator(line) {
                    assert!(
                        line_index < index,
                        "row {} autopilot line should follow validator line {line_index}",
                        row.name
                    );
                }
                if line.starts_with("[warn] stray-processes: ") {
                    assert!(
                        index < line_index,
                        "row {} autopilot line should precede stray line {line_index}",
                        row.name
                    );
                }
            }
        }
    }
}
