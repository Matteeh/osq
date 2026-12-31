//! Proves show, show --json and status name a done change whose archive stopped.

use std::fs;
use std::path::Path;

use osq_core::{Feature, Invocation};
use osq_feature_show::ShowFeature;

/// The proposal every scratch change writes.
const PROPOSAL: &str = "---\ntitle: A works\nverify: node --test tests/a.test.ts\nfeatures:\n  reads: []\n---\n## Goal\n\nA works.\n\n## Human steps\n\n### Before approval\n\nNone\n\n### After landing\n\nNone\n";
/// The single task every scratch change writes.
const TASK: &str = "---\ntitle: When a runs, it works\nverify: node --test tests/a.test.ts\nscope:\n  - src/a.ts\n---\n## Acceptance\n\n- [ ] A works.\n";

/// One row's files and its expected stopped-archive next step.
struct Row<'a> {
    /// Files under the change folder, on top of the approved change's own.
    files: &'a [(&'a str, &'a str)],
    /// The expected next state.
    state: &'a str,
    /// The expected next detail, when there is one.
    detail: Option<&'a str>,
    /// The expected next command.
    command: &'a str,
    /// The expected text after `Next: `.
    next: &'a str,
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// The trimmed line that starts with `prefix`.
fn line(text: &str, prefix: &str) -> String {
    text.lines()
        .find(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line starts with {prefix}"))
        .trim()
        .to_owned()
}

/// Proves the three rows of "Next step of a stopped archive" in text, JSON and status.
///
/// Covers: rust-show/next-step-of-a-stopped-archive
#[test]
fn next_step_of_a_stopped_archive() {
    let detail = "its archive stopped; this command says why, or archives it";
    let rows = [
        Row {
            files: &[(".run/done/1", "")],
            state: "blocked",
            detail: Some(detail),
            command: "osq archive 001",
            next: "blocked (its archive stopped; this command says why, or archives it) — osq archive 001",
        },
        Row {
            files: &[],
            state: "running",
            detail: Some("no task runs right now"),
            command: "osq show 001",
            next: "running (no task runs right now) — osq show 001",
        },
        Row {
            files: &[
                (".run/done/1", ""),
                (
                    ".run/regressed/change.md",
                    "---\nreason: commit_failed\n---\n",
                ),
            ],
            state: "dead",
            detail: None,
            command: "osq retry 001 change",
            next: "dead — osq retry 001 change",
        },
    ];
    for (index, row) in rows.iter().enumerate() {
        check_row(index, row);
    }
}

/// Builds one row's scratch change and checks its show text, JSON and status next step.
fn check_row(index: usize, row: &Row<'_>) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("show-archive-stopped-{index}"));
    let _ = fs::remove_dir_all(&root);
    let folder = root.join("openspec/changes/001-a");
    write(&folder.join("proposal.md"), PROPOSAL);
    write(&folder.join("tasks/1.md"), TASK);
    write(&folder.join(".run/approved"), "sha\n");
    write(&folder.join(".run/archive-tried"), "earlier\n");
    for (relative, text) in row.files {
        write(&folder.join(relative), text);
    }

    let text = ShowFeature
        .run(&Invocation::new(&root, "show", vec!["1".to_owned()]))
        .expect("the change is shown")
        .text;
    assert_eq!(
        line(&text, "Next: "),
        format!("Next: {}", row.next),
        "row {index} show text"
    );

    let json = ShowFeature
        .run(&Invocation::new(
            &root,
            "show",
            vec!["1".to_owned(), "--json".to_owned()],
        ))
        .expect("the change is shown as JSON")
        .text;
    let document: serde_json::Value = serde_json::from_str(&json).expect("the JSON parses");
    assert_eq!(
        document["next"]["state"], row.state,
        "row {index} JSON state"
    );
    match row.detail {
        Some(detail) => assert_eq!(
            document["next"]["detail"], detail,
            "row {index} JSON detail"
        ),
        None => assert!(
            document["next"]["detail"].is_null(),
            "row {index} JSON detail is null"
        ),
    }
    assert_eq!(
        document["next"]["command"], row.command,
        "row {index} JSON command"
    );

    let status = ShowFeature
        .run(&Invocation::new(&root, "status", Vec::new()))
        .expect("status runs")
        .text;
    let status_line = format!("  next: {}", row.next);
    assert!(
        status.lines().any(|line| line == status_line),
        "row {index} status holds {status_line:?}:\n{status}"
    );
}
