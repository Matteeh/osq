//! Proves the run feature records each verify's process beside the run lock.

mod support;

use std::path::{Path, PathBuf};

use support::{FOLDER, TASK};

/// The verify command every row runs, which checks its own record while it runs.
const COMMAND: &str = "sleep 0.3 && test -f src/a.txt && test -f openspec/changes/001-a/.run/running/1.verify.process.json";

/// One "Verifies are recorded while they run" row.
struct Row {
    /// The scratch folder's suffix and the row's label.
    name: &'static str,
    /// Whether the proposal holds the command instead of the task.
    proposal: bool,
}

/// Every "Verifies are recorded while they run" row, in the table's order.
const ROWS: &[Row] = &[
    Row {
        name: "verify-record-task",
        proposal: false,
    },
    Row {
        name: "verify-record-proposal",
        proposal: true,
    },
];

/// The fake pi's executable path, made absolute for `pi.bin`.
fn fake_pi() -> String {
    support::fixture("fake-pi")
        .join("run.sh")
        .to_string_lossy()
        .into_owned()
}

/// A YAML double-quoted scalar holding `text` unchanged.
fn quote(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// A task file whose verify runs the row's command.
fn task_markdown() -> String {
    format!(
        "---\ntitle: When run, it works\nverify: \"{}\"\nverify_starts: red\nscope:\n  - src/**\nentry: []\n---\n## Acceptance\n\n- [ ] When run, it works\n",
        quote(COMMAND)
    )
}

/// A proposal whose change verify runs the row's command.
fn proposal_markdown() -> String {
    format!(
        "---\ntitle: A change\nverify: \"{}\"\n---\n## Goal\n\nA change.\n\n## Verify\n\n`{}`\n",
        quote(COMMAND),
        COMMAND
    )
}

/// A committed fixture whose row's document holds the recorded verify.
fn repo(row: &Row) -> PathBuf {
    let root = support::repo(row.name);
    let config = format!(
        "[executor]\nharness = \"pi\"\n\n[pi]\nbin = \"{}\"\n",
        fake_pi()
    );
    support::write(&root, "osq.toml", config);
    support::write(&root, "fake-pi-mode", "done");
    if row.proposal {
        support::write(
            &root,
            &format!("openspec/changes/{FOLDER}/proposal.md"),
            proposal_markdown(),
        );
    } else {
        support::write(
            &root,
            &format!("openspec/changes/{FOLDER}/tasks/{TASK}.md"),
            task_markdown(),
        );
    }
    support::write_seal(&root);
    root
}

/// The files under the change's `.run/running/`, or none when it has no folder.
fn running_files(root: &Path) -> Vec<String> {
    let folder = support::change(root).join(".run").join("running");
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

/// Proves every row of the "Verifies are recorded while they run" table.
///
/// Covers: rust-run/verifies-are-recorded-while-they-run
#[test]
fn verifies_are_recorded_while_they_run() {
    for row in ROWS {
        let root = repo(row);
        let result = support::run(&root, &[FOLDER, TASK]);
        assert_eq!(
            result.expect("the row is done").text,
            format!("Task {TASK} of {FOLDER} done\n"),
            "{}",
            row.name
        );
        assert_eq!(
            running_files(&root),
            Vec::<String>::new(),
            "{}: the running folder holds no file",
            row.name
        );
    }
}
