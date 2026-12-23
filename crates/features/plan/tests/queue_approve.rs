//! Proves `queue approve`, its argument errors and the approval in the queue view.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_feature_plan::PlanFeature;
use sha2::{Digest, Sha256};

/// The two-item queue every approval row starts from.
const QUEUE: &str = "## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB.\n";

/// The record "Queue approved" writes.
const RECORD: &str = "---\napproved_at: 2026-10-24T12:00:00.000Z\napprover: \"\"\nitems:\n  a: sha256:385b8f156be919cc75a6262828b52ed52ef80c2b3e96394d93e63e97008c4f9a\n  b: sha256:884fa3bd023c88ffc6894adb16ead4141e7aefe357eb3b53cbd9fd0d097d0519\n---\n";

/// The record's hash, which the approval line names.
const HASH: &str = "sha256:e665172ef840c73854d31ae320ec2e27d069f3e5ca1cdd3c8b35c0faff1adedc";

/// The fixed clock "Queue approved" uses.
const NOW: i64 = 1_792_843_200_000;

/// The stop record "Queue approve clears a stop" starts from.
const STOP: &str = "---\nreason: not_approved\nitem: a\ncommand: osq queue approve\nat: 2026-10-22T10:00:00.000Z\n---\n";

/// The metadata a scratch repository's own git config carries.
struct Identity {
    /// The `user.name` value.
    name: &'static str,
    /// The `user.email` value.
    email: &'static str,
}

/// Creates an empty scratch root for one test, removing any left-over folder.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("queue_approve")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Writes one file under `root`, creating its parent folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the file's folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Writes the root's `openspec/queue.md`.
fn write_queue(root: &Path, text: &str) {
    write(root, "openspec/queue.md", text);
}

/// The root's queue approval record.
fn approval_path(root: &Path) -> PathBuf {
    root.join("openspec").join(".run").join("queue-approval.md")
}

/// The root's autopilot stop record.
fn stop_path(root: &Path) -> PathBuf {
    root.join("openspec").join(".run").join("autopilot-stop.md")
}

/// Runs one invocation of the feature at `now_ms`.
fn run(feature: &PlanFeature, root: &Path, args: &[&str]) -> Result<Output, FeatureError> {
    let args = args.iter().map(|arg| (*arg).to_owned()).collect();
    feature.run(&Invocation::new(root, "queue", args))
}

/// Runs `git` in `dir` with only the scratch repository's own settings.
fn git(dir: &Path, ceiling: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", ceiling)
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "maintenance.auto")
        .env("GIT_CONFIG_VALUE_0", "false")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed in {}: {}",
        args.join(" "),
        dir.display(),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Creates a repository with `vcs.enabled`, its own git identity and `QUEUE`.
fn git_repo(name: &str, identity: &Identity) -> PathBuf {
    let root = scratch(name);
    let root = fs::canonicalize(&root).expect("the scratch root resolves");
    git(&root, &root, &["init", "-q", "-b", "main"]);
    git(&root, &root, &["config", "user.name", identity.name]);
    git(&root, &root, &["config", "user.email", identity.email]);
    write(
        &root,
        "osq.toml",
        "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n",
    );
    write_queue(&root, QUEUE);
    root
}

/// Proves every row of "Queue approve argument errors".
///
/// Covers: rust-plan/queue-approve-argument-errors
#[test]
fn queue_approve_argument_errors() {
    let root = scratch("argument_errors");
    write_queue(&root, "## [a] A\n\nDepends on: nothing\n\nA.\n");
    let cases: [(&[&str], &str); 3] = [
        (
            &["approve", "x"],
            "usage of queue: expected no arguments, got 2",
        ),
        (&["Approve"], "usage of queue: expected no arguments, got 1"),
        (
            &["--approve"],
            "usage of queue: expected no arguments, got 1",
        ),
    ];
    for (args, expected) in cases {
        let error = run(&PlanFeature::new(), &root, args).expect_err("the invocation fails");
        assert_eq!(error.to_string(), expected, "args {args:?}");
        match error {
            FeatureError::Usage { command, .. } => assert_eq!(command, "queue"),
            other => panic!("args {args:?} gave {other:?}, not a usage error"),
        }
        assert!(
            !root.join("openspec").join(".run").exists(),
            "args {args:?} wrote no openspec/.run"
        );
    }
}

/// Proves "Queue approved".
///
/// Covers: rust-plan/queue-approved
#[test]
fn queue_approved() {
    let root = scratch("approved");
    write_queue(&root, QUEUE);
    let output = run(&PlanFeature::at(NOW), &root, &["approve"]).expect("the queue is approved");
    assert_eq!(
        output.text,
        format!(
            "Approved 2 queue items ({HASH})\nAutopilot is off; set enabled under [autopilot] in osq.toml to run the queue"
        )
    );
    let record = fs::read_to_string(approval_path(&root)).expect("the record is written");
    assert_eq!(record, RECORD, "the record's bytes");
}

/// Proves "Queue approved with autopilot on".
///
/// Covers: rust-plan/queue-approved-with-autopilot-on
#[test]
fn queue_approved_with_autopilot_on() {
    let root = scratch("approved_with_autopilot_on");
    write_queue(&root, QUEUE);
    write(&root, "osq.toml", "[autopilot]\nenabled = true\n");
    let output = run(&PlanFeature::at(NOW), &root, &["approve"]).expect("the queue is approved");
    assert_eq!(output.text, format!("Approved 2 queue items ({HASH})"));
}

/// Proves every row of "Queue approver from git".
///
/// Covers: rust-plan/queue-approver-from-git
#[test]
fn queue_approver_from_git() {
    let cases = [
        (
            "ann",
            Identity {
                name: "Ann Example",
                email: "ann@example.com",
            },
            "approver: Ann Example <ann@example.com>",
        ),
        (
            "quoted",
            Identity {
                name: "Ann: \"Q\"",
                email: "a@b",
            },
            "approver: 'Ann: \"Q\" <a@b>'",
        ),
    ];
    for (name, identity, line) in cases {
        let root = git_repo(name, &identity);
        run(&PlanFeature::at(NOW), &root, &["approve"]).expect("the queue is approved");
        let record = fs::read_to_string(approval_path(&root)).expect("the record is written");
        assert!(
            record.lines().any(|held| held == line),
            "row {name} record holds {line}:\n{record}"
        );
    }
}

/// Proves "Queue approve clears a stop".
///
/// Covers: rust-plan/queue-approve-clears-a-stop
#[test]
fn queue_approve_clears_a_stop() {
    let root = scratch("clears_a_stop");
    write_queue(&root, QUEUE);
    write(&root, "openspec/.run/autopilot-stop.md", STOP);
    run(&PlanFeature::at(NOW), &root, &["approve"]).expect("the queue is approved");
    assert!(!stop_path(&root).exists(), "the stop record is gone");
    let record = fs::read_to_string(approval_path(&root)).expect("the record is written");
    assert_eq!(record, RECORD, "the record's bytes");
}

/// Proves a stop record that cannot be removed fails the approval.
///
/// Implements: rust-plan/queue-approve
#[test]
fn queue_approve_refuses_a_stop_it_cannot_remove() {
    let root = scratch("stop_not_removable");
    write_queue(&root, QUEUE);
    fs::create_dir_all(stop_path(&root)).expect("the stop path is a directory");
    let error = run(&PlanFeature::at(NOW), &root, &["approve"])
        .expect_err("approval fails when the stop cannot be removed");
    match error {
        FeatureError::Failed { command, .. } => assert_eq!(command, "queue"),
        other => panic!("it gave {other:?}, not a failed error"),
    }
}

/// Proves every row of "Unreadable queue is not approved".
///
/// Covers: rust-plan/unreadable-queue-is-not-approved
#[test]
fn unreadable_queue_is_not_approved() {
    let cases: [(&str, Option<&str>); 3] = [
        ("no queue", None),
        ("missing dependency line", Some("## [a] A\n\nA.\n")),
        (
            "bad slug",
            Some("## [Bad Slug] Broken\n\nDepends on: nothing\n\nY.\n"),
        ),
    ];
    for (name, queue) in cases {
        let root = scratch(&format!("unreadable_{}", name.replace(' ', "_")));
        if let Some(queue) = queue {
            write_queue(&root, queue);
        }
        write(&root, "openspec/.run/autopilot-stop.md", STOP);
        let queue_error = run(&PlanFeature::new(), &root, &[]).expect_err("queue fails");
        let approve_error =
            run(&PlanFeature::at(NOW), &root, &["approve"]).expect_err("approve fails");
        assert_eq!(
            approve_error.to_string(),
            queue_error.to_string(),
            "row {name} keeps queue's message"
        );
        match approve_error {
            FeatureError::Failed { command, .. } => assert_eq!(command, "queue"),
            other => panic!("row {name} gave {other:?}, not a failed error"),
        }
        assert!(
            !approval_path(&root).exists(),
            "row {name} writes no record"
        );
        let stop = fs::read_to_string(stop_path(&root)).expect("the stop record is read");
        assert_eq!(stop, STOP, "row {name} leaves the stop record unchanged");
    }
}

/// Proves "Queue view with an approval".
///
/// Covers: rust-plan/queue-view-with-an-approval
#[test]
fn queue_view_with_an_approval() {
    let root = scratch("view_with_an_approval");
    write_queue(&root, QUEUE);
    run(&PlanFeature::at(NOW), &root, &["approve"]).expect("the queue is approved");
    write_queue(
        &root,
        "## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: a\n\nB changed.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n",
    );
    let output = run(&PlanFeature::new(), &root, &[]).expect("the queue reads");
    let expected = [
        "Queue:",
        &format!("Approved by  at 2026-10-24T12:00:00.000Z ({HASH})"),
        "  a: A [unplanned] rejections: 0 approved",
        "  b: B [unplanned] rejections: 0 unmet: a changed since approval",
        "  c: C [unplanned] rejections: 0 not approved",
    ];
    assert_eq!(output.text, expected.join("\n"));
}

/// Proves "Unparsable approval is no approval".
///
/// Covers: rust-plan/unparsable-approval-is-no-approval
#[test]
fn unparsable_approval_is_no_approval() {
    let root = scratch("unparsable_approval");
    write_queue(&root, QUEUE);
    write(
        &root,
        "openspec/.run/queue-approval.md",
        "---\napproved_at: [\n---\n",
    );
    let output = run(&PlanFeature::new(), &root, &[]).expect("the queue reads");
    let expected = [
        "Queue:",
        "  a: A [unplanned] rejections: 0",
        "  b: B [unplanned] rejections: 0 unmet: a",
    ];
    assert_eq!(output.text, expected.join("\n"));
}

/// Proves the approval time is written as `toISOString` writes it, to the
/// minute, second and millisecond.
///
/// Implements: rust-plan/queue-approve
#[test]
fn approved_at_names_every_time_part() {
    let root = scratch("approved_at_parts");
    write_queue(&root, "## [a] A\n\nDepends on: nothing\n\nA.\n");
    // 2026-10-24T12:34:56.789Z.
    run(&PlanFeature::at(1_792_845_296_789), &root, &["approve"]).expect("the queue is approved");
    let record = fs::read_to_string(approval_path(&root)).expect("the record is written");
    assert!(
        record
            .lines()
            .any(|line| line == "approved_at: 2026-10-24T12:34:56.789Z"),
        "the record names the time:\n{record}"
    );
}

/// Proves an approval of an empty queue shows the approval line above
/// `(no items)`.
///
/// Implements: rust-plan/queue-approval-text
#[test]
fn empty_queue_with_an_approval() {
    let root = scratch("empty_queue_approval");
    let record = "---\napproved_at: 2026-10-24T12:00:00.000Z\napprover: Ann\nitems: {}\n---\n";
    write_queue(&root, "# Queue\n\nNothing yet.\n");
    write(&root, "openspec/.run/queue-approval.md", record);
    let mut hash = String::from("sha256:");
    for byte in Sha256::digest(record.as_bytes()) {
        let _ = write!(hash, "{byte:02x}");
    }
    let output = run(&PlanFeature::new(), &root, &[]).expect("the queue reads");
    let expected = [
        "Queue:",
        &format!("Approved by Ann at 2026-10-24T12:00:00.000Z ({hash})"),
        "  (no items)",
    ];
    assert_eq!(output.text, expected.join("\n"));
}
