//! Proves the run feature's format step runs each language's formatter on its
//! own changed scoped files and records one `format_ran` event per run.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::{Event, FormatRanData, parse_event_line};
use support::{FOLDER, TASK};

/// The baseline `crates/x/Cargo.toml` committed with every format repository.
const CARGO_TOML: &str = "[package]\nname = \"x\"\nversion = \"0.0.0\"\nedition = \"2024\"\n";

/// The `crates/x/Cargo.toml` text after the fake pi adds a line to it.
const CARGO_TOML_WITH_X: &str =
    "[package]\nname = \"x\"\nversion = \"0.0.0\"\nedition = \"2024\"\n# x\n";

/// The files the fake pi writes in the main format scenarios.
const MAIN_FILES: &[(&str, &str)] = &[
    ("src/a.ts", "const a = 1;\n"),
    ("crates/x/src/lib.rs", "pub fn lib() {}\n"),
    ("crates/x/tests/fixtures/golden.ts", "const golden = 1;\n"),
    ("notes.md", "# Notes\n"),
];

/// The fake pi's executable path, made absolute for `pi.bin`.
fn format_pi() -> String {
    support::fixture("format-pi")
        .join("run.sh")
        .to_string_lossy()
        .into_owned()
}

/// The fake formatter's executable path, made absolute for `[format]`.
fn formatter() -> String {
    support::fixture("format-pi")
        .join("format.sh")
        .to_string_lossy()
        .into_owned()
}

/// One language's configured format command.
fn formatter_command(language: &str) -> String {
    format!("{} {language} {{files}}", formatter())
}

/// The `[format]` table with both TypeScript and Rust commands.
fn both_format() -> String {
    format!(
        "[format]\ntypescript = \"{}\"\nrust = \"{}\"\n",
        formatter_command("typescript"),
        formatter_command("rust")
    )
}

/// The `[format]` table with only the Rust command.
fn rust_only_format() -> String {
    format!("[format]\nrust = \"{}\"\n", formatter_command("rust"))
}

/// The task file with a `**` scope and a verify that always passes.
fn task_markdown() -> String {
    "---\ntitle: When run, it works\nverify: \"true\"\nverify_starts: any\nscope:\n  - \"**\"\nentry: []\n---\n## Acceptance\n\n- [ ] When run, it works\n".to_owned()
}

/// A fresh committed format repository with the given optional `[format]` table.
fn repo(name: &str, format_table: Option<&str>) -> PathBuf {
    let root = support::scratch(name);
    support::copy_tree(&support::fixture("run-project"), &root);
    support::remove(&root, "src/Cargo.toml");
    support::write(
        &root,
        "package.json",
        "{\"name\": \"fixture\", \"private\": true}\n",
    );
    support::write(&root, "crates/x/Cargo.toml", CARGO_TOML);
    support::write(&root, "crates/x/src/old.rs", "pub fn old() {}\n");
    support::write(&root, "src/a.ts", "const before = 1;\n");
    support::write(
        &root,
        &format!("openspec/changes/{FOLDER}/tasks/{TASK}.md"),
        task_markdown(),
    );
    support::git(&root, &["init", "-q"]);
    support::git(&root, &["add", "-A"]);
    support::git(&root, &["commit", "-q", "-m", "fixture"]);
    let mut config = format!(
        "[executor]\nharness = \"pi\"\n\n[pi]\nbin = \"{}\"\n\n",
        format_pi()
    );
    if let Some(table) = format_table {
        config.push_str(table);
    }
    support::write(&root, "osq.toml", config);
    support::write_seal(&root);
    root
}

/// The folder beside the project the fake pi copies over it.
fn writes_folder(root: &Path) -> PathBuf {
    PathBuf::from(format!("{}.writes", root.display()))
}

/// The file beside the project listing paths the fake pi deletes.
fn deletes_file(root: &Path) -> PathBuf {
    PathBuf::from(format!("{}.deletes", root.display()))
}

/// Replaces the fake pi's write folder and delete list with this run's.
fn prepare_writes(root: &Path, files: &[(&str, &str)], deletes: &[&str]) {
    let writes = writes_folder(root);
    let _ = fs::remove_dir_all(&writes);
    let deletes_path = deletes_file(root);
    let _ = fs::remove_file(&deletes_path);
    if !files.is_empty() {
        fs::create_dir_all(&writes).expect("the write folder is created");
        for (path, text) in files {
            support::write(&writes, path, text);
        }
    }
    if !deletes.is_empty() {
        fs::write(&deletes_path, format!("{}\n", deletes.join("\n")))
            .expect("the delete list is written");
    }
}

/// The `format_ran` event payloads of task 1, in event order.
fn format_events(root: &Path) -> Vec<FormatRanData> {
    support::read_text(
        root,
        &format!("openspec/changes/{FOLDER}/.run/events/{TASK}.jsonl"),
    )
    .lines()
    .filter(|line| !line.trim().is_empty())
    .filter_map(
        |line| match parse_event_line(line).expect("the event parses").event {
            Event::FormatRan(data) => Some(data),
            _ => None,
        },
    )
    .collect()
}

/// Runs task 1 and expects it to be done.
fn done(root: &Path) -> String {
    support::run(root, &[FOLDER, TASK])
        .expect("the task is done")
        .text
}

/// The last non-empty line of a file under `root`.
fn last_line(root: &Path, relative: &str) -> String {
    support::read_text(root, relative)
        .lines()
        .rev()
        .find(|line| !line.is_empty())
        .expect("the file has a line")
        .to_owned()
}

/// Proves "Files formatted by their language".
///
/// Covers: rust-run/files-formatted-by-their-language
#[test]
fn files_formatted_by_their_language() {
    let root = repo("format-language", Some(&both_format()));
    prepare_writes(&root, MAIN_FILES, &[]);
    assert_eq!(done(&root), format!("Task {TASK} of {FOLDER} done\n"));
    assert_eq!(last_line(&root, "src/a.ts"), "typescript formatted");
    assert_eq!(last_line(&root, "crates/x/src/lib.rs"), "rust formatted");
    assert_eq!(
        support::read_text(&root, "crates/x/tests/fixtures/golden.ts"),
        "const golden = 1;\n"
    );
    assert_eq!(support::read_text(&root, "notes.md"), "# Notes\n");
}

/// Proves "Format events".
///
/// Covers: rust-run/format-events
#[test]
fn format_events_are_recorded_per_language() {
    let root = repo("format-events", Some(&both_format()));
    prepare_writes(&root, MAIN_FILES, &[]);
    assert_eq!(done(&root), format!("Task {TASK} of {FOLDER} done\n"));
    let events = format_events(&root);
    assert_eq!(events.len(), 2, "two format_ran events");
    let ts = &events[0];
    assert_eq!(ts.files, vec!["src/a.ts".to_owned()]);
    assert_eq!(
        ts.command,
        formatter_command("typescript").replace("{files}", "'src/a.ts'")
    );
    assert_eq!(ts.exit_code, 0);
    assert!(!ts.timed_out);
    assert!(ts.output.is_none(), "blank output is left out");
    let rust = &events[1];
    assert_eq!(rust.files, vec!["crates/x/src/lib.rs".to_owned()]);
    assert_eq!(
        rust.command,
        formatter_command("rust").replace("{files}", "'crates/x/src/lib.rs'")
    );
    assert_eq!(rust.exit_code, 0);
    assert!(!rust.timed_out);
    assert!(rust.output.is_none(), "blank output is left out");
    assert!(
        !support::exists(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/running/{TASK}.format.process.json")
        ),
        "the format process record is removed after the run"
    );
}

/// Proves the row with no `[format]` table.
fn case_no_format_table() {
    let root = repo("format-no-table", None);
    prepare_writes(&root, MAIN_FILES, &[]);
    assert_eq!(done(&root), format!("Task {TASK} of {FOLDER} done\n"));
    assert_eq!(
        support::read_text(&root, "src/a.ts"),
        "const a = 1;\n",
        "src/a.ts is as the fake pi wrote it"
    );
    assert_eq!(
        support::read_text(&root, "crates/x/src/lib.rs"),
        "pub fn lib() {}\n",
        "crates/x/src/lib.rs is as the fake pi wrote it"
    );
    assert!(format_events(&root).is_empty(), "no format_ran event");
}

/// Proves the row with only the Rust format command set.
fn case_only_rust() {
    let root = repo("format-rust-only", Some(&rust_only_format()));
    prepare_writes(&root, MAIN_FILES, &[]);
    assert_eq!(done(&root), format!("Task {TASK} of {FOLDER} done\n"));
    assert_eq!(
        support::read_text(&root, "src/a.ts"),
        "const a = 1;\n",
        "src/a.ts is as the fake pi wrote it"
    );
    let events = format_events(&root);
    assert_eq!(events.len(), 1, "one format_ran event");
    assert_eq!(events[0].files, vec!["crates/x/src/lib.rs".to_owned()]);
}

/// Proves the row where the fake pi also changes `crates/x/Cargo.toml`.
fn case_manifest_left_alone() {
    let root = repo("format-manifest", Some(&both_format()));
    let mut files = MAIN_FILES.to_vec();
    files.push(("crates/x/Cargo.toml", CARGO_TOML_WITH_X));
    prepare_writes(&root, &files, &[]);
    assert_eq!(done(&root), format!("Task {TASK} of {FOLDER} done\n"));
    let events = format_events(&root);
    let rust = events
        .iter()
        .find(|event| event.files == vec!["crates/x/src/lib.rs".to_owned()])
        .expect("the rust format_ran event");
    assert_eq!(rust.files, vec!["crates/x/src/lib.rs".to_owned()]);
    assert!(
        support::read_text(&root, "crates/x/Cargo.toml").ends_with("# x\n"),
        "Cargo.toml keeps its last line"
    );
}

/// Proves the row where the fake pi deletes a committed Rust file.
fn case_deleted_only() {
    let root = repo("format-deleted", Some(&both_format()));
    prepare_writes(&root, &[], &["crates/x/src/old.rs"]);
    assert_eq!(done(&root), format!("Task {TASK} of {FOLDER} done\n"));
    assert!(
        !support::exists(&root, "crates/x/src/old.rs"),
        "the committed Rust file is deleted"
    );
    assert!(format_events(&root).is_empty(), "no format_ran event");
}

/// Proves every row of "Files the format step leaves alone".
///
/// Covers: rust-run/files-the-format-step-leaves-alone
#[test]
fn files_the_format_step_leaves_alone() {
    case_no_format_table();
    case_only_rust();
    case_manifest_left_alone();
    case_deleted_only();
}

/// Proves "A failing formatter does not decide the task".
///
/// Covers: rust-run/a-failing-formatter-does-not-decide-the-task
#[test]
fn a_failing_formatter_does_not_decide_the_task() {
    let table = format!(
        "[format]\ntypescript = \"{}\"\nrust = \"sh -c 'exit 3' {{files}}\"\n",
        formatter_command("typescript")
    );
    let root = repo("format-failing", Some(&table));
    prepare_writes(&root, MAIN_FILES, &[]);
    assert_eq!(done(&root), format!("Task {TASK} of {FOLDER} done\n"));
    let events = format_events(&root);
    let rust = events
        .iter()
        .find(|event| event.files == vec!["crates/x/src/lib.rs".to_owned()])
        .expect("the rust format_ran event");
    assert_eq!(rust.exit_code, 3);
}
