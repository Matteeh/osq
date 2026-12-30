//! Proves the steps operation answers with every step time osq recorded.

mod summary_support;

use std::path::Path;
use std::process::Command;

use osq_core::{Call, Feature};
use osq_feature_report::ReportFeature;
use serde_json::{Value, json};

use summary_support::{scratch, write};

/// Runs git in `root` with settings and a commit time of its own.
fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "Osq Tester")
        .env("GIT_AUTHOR_EMAIL", "tester@example.com")
        .env("GIT_COMMITTER_NAME", "Osq Tester")
        .env("GIT_COMMITTER_EMAIL", "tester@example.com")
        .env("GIT_COMMITTER_DATE", "2026-10-01T09:00:00Z")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {}: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Archives the change `folder` at `archived` with one task that ran.
fn archive(root: &Path, folder: &str, archived: &str) {
    let run = root
        .join("openspec/changes/archive")
        .join(folder)
        .join(".run");
    write(&run.join("approved"), "sha256:a\n");
    write(
        &run.join("events/change.jsonl"),
        &format!(
            "{}\n{{\"type\":\"archived\",\"timestamp\":\"{archived}\",\"data\":{{\"archivePath\":\"x\"}}}}\n",
            r#"{"type":"approved","timestamp":"2026-10-01T03:00:00.000Z","data":{"hash":"sha256:a","targets":[],"planEditedAt":"2026-10-01T02:30:00.000Z"}}"#,
        ),
    );
    write(
        &run.join("events/1.jsonl"),
        concat!(
            r#"{"type":"started","timestamp":"2026-10-01T04:00:00.000Z","data":{}}"#,
            "\n",
            r#"{"type":"dead","timestamp":"2026-10-01T04:10:00.000Z","data":{"reason":"verify_red"}}"#,
            "\n",
            r#"{"type":"done","timestamp":"2026-10-01T06:00:00.000Z","data":{}}"#,
            "\n",
        ),
    );
}

/// Asks the operation on `root`.
fn steps(root: &Path) -> Value {
    ReportFeature
        .call(&Call::new(root, "steps", json!({})))
        .expect("the steps operation answers")
        .document
}

/// The folders of the document's changes, in order.
fn folders(document: &Value) -> Vec<&str> {
    document["changes"]
        .as_array()
        .expect("changes is a list")
        .iter()
        .filter_map(|change| change["change"].as_str())
        .collect()
}

/// Proves the document with git on, then with git off, and its order.
///
/// Covers: rust-report/steps-of-finished-changes
#[test]
fn steps_of_finished_changes() {
    let root = scratch("steps-operation", "steps");
    write(
        &root.join("osq.toml"),
        "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n",
    );
    archive(&root, "001-a", "2026-10-01T08:00:00.000Z");
    archive(&root, "002-b", "2026-10-02T08:00:00.000Z");
    archive(&root, "004-same", "2026-10-01T08:00:00.000Z");
    archive(&root, "005-soon", "soon");
    write(&root.join("openspec/changes/003-c/proposal.md"), "# C\n");
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["add", "-A"]);
    git(
        &root,
        &["commit", "-q", "-m", "osq: 001 a\n\nOsq-Change: 001-a"],
    );

    let document = steps(&root);
    assert_eq!(folders(&document), ["002-b", "004-same", "001-a"]);
    let expected = json!({
        "change": "001-a",
        "planned": "2026-10-01T02:30:00.000Z",
        "approved": "2026-10-01T03:00:00.000Z",
        "started": "2026-10-01T04:00:00.000Z",
        "built": "2026-10-01T06:00:00.000Z",
        "finished": "2026-10-01T08:00:00.000Z",
        "landed": "2026-10-01T09:00:00.000Z",
        "stops": [
            { "task": "1", "reason": "verify_red", "at": "2026-10-01T04:10:00.000Z" }
        ],
    });
    assert_eq!(document["changes"][2], expected);
    assert_eq!(document["changes"][0]["landed"], json!(null), "not landed");

    write(&root.join("osq.toml"), "[vcs]\nenabled = false\n");
    assert_eq!(steps(&root)["changes"][2]["landed"], json!(null), "git off");

    write(&root.join("osq.toml"), "[vcs]\nenabled = \"yes\"\n");
    let error = ReportFeature
        .call(&Call::new(&root, "steps", json!({})))
        .expect_err("a config that cannot be read fails");
    assert!(error.to_string().starts_with("report failed: "), "{error}");
}

/// Proves only the newest 60 finished changes are read.
///
/// Covers: rust-report/a-long-history
#[test]
fn a_long_history() {
    let root = scratch("steps-operation", "long");
    write(&root.join("osq.toml"), "[vcs]\nenabled = false\n");
    assert_eq!(steps(&root), json!({ "changes": [] }), "no change");
    for minute in 0..61 {
        archive(
            &root,
            &format!("{:03}-x", minute + 1),
            &format!(
                "2026-10-01T{:02}:{:02}:00.000Z",
                8 + minute / 60,
                minute % 60
            ),
        );
    }
    let document = steps(&root);
    let found = folders(&document);
    assert_eq!(found.len(), 60);
    assert_eq!((found[0], found[59]), ("061-x", "002-x"));
}
