//! Proves the queue approval items the inbox lists.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Feature, Invocation};
use osq_feature_inbox::InboxFeature;
use osq_kernel_storage::{QueueApprovalEntry, read_queue_entries, write_queue_approval};

/// The queue every scenario starts from.
const QUEUE: &str = "## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n";

/// A fresh scratch project root, with anything at that name removed.
fn project(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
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

/// Writes the scratch project's queue and the approval record of the rows.
fn approved_project(name: &str) -> PathBuf {
    let root = project(name);
    write(&root.join("openspec/queue.md"), QUEUE);
    let entries = read_queue_entries(&root);
    let hash_a = entries
        .iter()
        .find(|entry| entry.slug == "a")
        .map(|entry| entry.hash.clone())
        .expect("the queue holds item a");
    let record = write_queue_approval(
        &root,
        &[
            QueueApprovalEntry {
                slug: String::from("a"),
                hash: hash_a,
            },
            QueueApprovalEntry {
                slug: String::from("b"),
                hash: String::from("sha256:old"),
            },
        ],
        "Ann",
        "2026-11-22T10:00:00.000Z",
    )
    .expect("the approval record is written");
    assert_eq!(record.items.len(), 2);
    root
}

/// The full text the three groups give.
fn text(needs_you: &[&str], running: &[&str], landed: &[&str]) -> String {
    let mut text = String::from("Needs you\n");
    if needs_you.is_empty() {
        text.push_str("  (none)\n");
    } else {
        for line in needs_you {
            text.push_str(line);
            text.push('\n');
        }
    }
    text.push_str("Running\n");
    if running.is_empty() {
        text.push_str("  (none)\n");
    } else {
        for line in running {
            text.push_str(line);
            text.push('\n');
        }
    }
    text.push_str("Landed since last look\n");
    if landed.is_empty() {
        text.push_str("  (none)\n");
    } else {
        for line in landed {
            text.push_str(line);
            text.push('\n');
        }
    }
    text
}

/// Runs the inbox command on a root with a scratch home.
fn inbox(root: &Path, args: &[&str]) -> String {
    let invocation = Invocation::new(
        root,
        "inbox",
        args.iter().map(|a| (*a).to_owned()).collect(),
    );
    InboxFeature::new()
        .with_home(home_for(root))
        .run(&invocation)
        .expect("inbox succeeds")
        .text
}

/// Covers: rust-inbox/queue-items-after-an-approval
#[test]
fn queue_items_after_an_approval() {
    let root = approved_project("inbox_queue_after_approval");
    assert_eq!(
        inbox(&root, &[]),
        text(
            &[
                "  b: B — changed since approval — osq queue approve",
                "  c: C — not approved — osq queue approve",
            ],
            &[],
            &[],
        )
    );
}

/// Covers: rust-inbox/no-queue-items-without-an-approval
#[test]
fn no_queue_items_without_an_approval() {
    let root = project("inbox_queue_no_approval");
    write(&root.join("openspec/queue.md"), QUEUE);
    assert_eq!(inbox(&root, &[]), "Inbox empty.\n");

    write(
        &root.join("openspec/.run/queue-approval.md"),
        "---\napproved_at: [\n---\n",
    );
    assert_eq!(inbox(&root, &[]), "Inbox empty.\n");
}

/// Covers: rust-inbox/queue-items-in-json
#[test]
fn queue_items_in_json() {
    let root = approved_project("inbox_queue_json");
    assert_eq!(
        inbox(&root, &["--json"]),
        r#"{
  "needsYou": [
    {
      "kind": "queue-item",
      "change": {
        "id": "b",
        "title": "B"
      },
      "task": null,
      "command": "osq queue approve",
      "queueItem": {
        "slug": "b",
        "approval": "changed"
      }
    },
    {
      "kind": "queue-item",
      "change": {
        "id": "c",
        "title": "C"
      },
      "task": null,
      "command": "osq queue approve",
      "queueItem": {
        "slug": "c",
        "approval": "unapproved"
      }
    }
  ],
  "running": [],
  "landed": []
}
"#
    );
}
