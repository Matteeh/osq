//! Proves the inbox names a done change whose archive stopped, and leaves out
//! every change that does not hold the stopped archive's facts.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Feature, Invocation};
use osq_feature_inbox::InboxFeature;

/// The done event line both the task stream and `.run/archive-tried` hold.
const DONE_LINE: &str =
    "{\"type\":\"done\",\"timestamp\":\"2026-10-22T12:00:00.000Z\",\"data\":{\"task\":\"1\"}}\n";

/// A fresh scratch project root named after the test.
fn project(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("inbox_archive_stopped")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    root
}

/// A fresh empty scratch home under `CARGO_TARGET_TMPDIR`, named after `root`.
fn home_for(root: &Path) -> PathBuf {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let name = root
        .strip_prefix(base)
        .unwrap_or(root)
        .to_string_lossy()
        .replace(['/', '\\'], "_");
    let home = base.join(format!("{name}_home"));
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).expect("the scratch home is created");
    home
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file's parent exists"))
        .expect("the file's parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Runs the inbox command on `root` with a scratch home.
fn inbox(root: &Path, args: &[&str]) -> String {
    let invocation = Invocation::new(
        root,
        "inbox",
        args.iter().map(|arg| (*arg).to_owned()).collect(),
    );
    InboxFeature::new()
        .with_home(home_for(root))
        .run(&invocation)
        .expect("inbox succeeds")
        .text
}

/// Writes the approved active change `001-a` whose archive stopped.
fn stopped_change(root: &Path) -> PathBuf {
    let dir = root.join("openspec/changes/001-a");
    write(
        &dir.join("proposal.md"),
        "---\ntitle: Stops\nverify: cargo test\n---\n## Goal\n\nGoal.\n",
    );
    write(&dir.join("tasks/1.md"), "---\ntitle: When one runs\n---\n");
    write(&dir.join(".run/approved"), "sha256:0001\n");
    write(&dir.join(".run/done/1"), "");
    write(&dir.join(".run/events/1.jsonl"), DONE_LINE);
    write(&dir.join(".run/archive-tried"), DONE_LINE);
    dir
}

/// Proves the Needs you group names the stopped archive in text and JSON.
///
/// Covers: rust-inbox/inbox-names-a-stopped-archive
#[test]
fn inbox_names_a_stopped_archive() {
    let root = project("inbox_names_a_stopped_archive");
    stopped_change(&root);
    assert_eq!(
        inbox(&root, &[]),
        concat!(
            "Needs you\n",
            "  001: Stops — archive stopped — osq archive 001\n",
            "Running\n",
            "  (none)\n",
            "Landed since last look\n",
            "  (none)\n",
        )
    );
    assert_eq!(
        inbox(&root, &["--json"]),
        r#"{
  "needsYou": [
    {
      "kind": "archive-stopped",
      "change": {
        "id": "001",
        "title": "Stops"
      },
      "task": null,
      "command": "osq archive 001"
    }
  ],
  "running": [],
  "landed": []
}
"#
    );
}

/// One row of the "No stopped archive item" table.
type Row = (&'static str, fn(&Path, &Path));

/// Proves each row of the table gives no stopped archive item.
///
/// Covers: rust-inbox/no-stopped-archive-item
#[test]
fn no_stopped_archive_item() {
    let rows: [Row; 6] = [
        ("no_archive_tried", |_root, dir| {
            fs::remove_file(dir.join(".run/archive-tried")).expect("the tried record is removed");
        }),
        ("no_task_event", |_root, dir| {
            fs::remove_file(dir.join(".run/events/1.jsonl")).expect("the event is removed");
        }),
        ("no_task_file", |_root, dir| {
            fs::remove_file(dir.join("tasks/1.md")).expect("the task file is removed");
        }),
        ("no_approval", |_root, dir| {
            fs::remove_file(dir.join(".run/approved")).expect("the approval is removed");
        }),
        ("change_regressed", |_root, dir| {
            write(
                &dir.join(".run/events/change.jsonl"),
                "{\"type\":\"regressed\",\"timestamp\":\"2026-10-22T12:01:00.000Z\",\"data\":{\"task\":\"change\",\"reason\":\"commit_failed\"}}\n",
            );
        }),
        ("rejected", |root, dir| {
            let rejected = root.join("openspec/changes/rejected/001-a");
            fs::create_dir_all(rejected.parent().expect("the rejected parent exists"))
                .expect("the rejected folder is created");
            fs::rename(dir, rejected).expect("the change is moved");
        }),
    ];
    for (name, mutate) in rows {
        let root = project(&format!("no_stopped_archive_item_{name}"));
        let dir = stopped_change(&root);
        mutate(&root, &dir);
        let text = inbox(&root, &[]);
        assert!(
            !text.contains("archive stopped"),
            "row {name} holds archive stopped:\n{text}"
        );
    }
}
