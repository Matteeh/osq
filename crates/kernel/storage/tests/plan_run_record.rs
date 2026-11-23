//! Proves the bytes and the planner run of a change's `.run/plan-run.md`.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::AutoSteerOutcome;
use osq_kernel_storage::{
    PlanRunRecord, change_folder_seal, read_plan_run, read_plan_run_record, write_plan_run,
};

/// The fixtures TypeScript's `writePlanRunRecord` printed.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-run")
}

/// A fresh scratch change folder named after the test and row.
fn scratch(test: &str, row: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_run_record")
        .join(test)
        .join(row);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the scratch change folder is created");
    folder
}

/// One fixture row: its file name and the record TypeScript wrote for it.
struct Fixture {
    /// The fixture file's name.
    name: &'static str,
    /// The record TypeScript wrote.
    record: PlanRunRecord,
}

/// The four records of "Plan run records match TypeScript".
fn fixture_rows() -> Vec<Fixture> {
    vec![
        Fixture {
            name: "running.md",
            record: PlanRunRecord {
                outcome: AutoSteerOutcome::Running,
                changed: Vec::new(),
                at: String::from("2026-11-21T10:00:00.000Z"),
                pid: Some(4242),
                hash: None,
                detail: None,
            },
        },
        Fixture {
            name: "ready.md",
            record: PlanRunRecord {
                outcome: AutoSteerOutcome::Ready,
                changed: vec![String::from("proposal.md"), String::from("tasks/1.md")],
                at: String::from("2026-11-21T10:30:00.000Z"),
                pid: None,
                hash: Some(String::from("sha256:ab")),
                detail: None,
            },
        },
        Fixture {
            name: "lint-red.md",
            record: PlanRunRecord {
                outcome: AutoSteerOutcome::LintRed,
                changed: vec![String::from("proposal.md")],
                at: String::from("2026-11-21T10:30:00.000Z"),
                pid: None,
                hash: Some(String::from("sha256:ab")),
                detail: Some(String::from("- proposal.md: missing ## Surface")),
            },
        },
        Fixture {
            name: "failed.md",
            record: PlanRunRecord {
                outcome: AutoSteerOutcome::Failed,
                changed: Vec::new(),
                at: String::from("2026-11-21T10:30:00.000Z"),
                pid: None,
                hash: None,
                detail: Some(String::from("pi exited 1")),
            },
        },
    ]
}

/// Writes `.run/plan-run.md` with the given text.
fn write_record(folder: &Path, text: &str) {
    let run = folder.join(".run");
    fs::create_dir_all(&run).expect("create .run");
    fs::write(run.join("plan-run.md"), text).expect("write plan-run.md");
}

/// Copies one fixture into a scratch folder and reads it back.
#[test]
fn fixtures_write_and_read_back() {
    for fixture in fixture_rows() {
        let bytes =
            fs::read(fixtures().join(fixture.name)).expect("read the TypeScript fixture bytes");
        let written = scratch("write", fixture.name);
        write_plan_run(&written, &fixture.record).expect("write the record");
        assert_eq!(
            fs::read(written.join(".run/plan-run.md")).expect("read the written record"),
            bytes,
            "{} must hold TypeScript's bytes",
            fixture.name
        );

        let read = scratch("read", fixture.name);
        write_record(
            &read,
            &String::from_utf8(bytes).expect("the fixture is UTF-8"),
        );
        assert_eq!(
            read_plan_run_record(&read),
            Some(fixture.record),
            "{} must read back",
            fixture.name
        );
    }
}

/// One text that must not read as a record.
struct Unreadable {
    /// The scratch row's name.
    name: &'static str,
    /// The record's text, or `None` for no file.
    text: Option<&'static str>,
}

/// The texts of "Plan run records that do not read".
fn unreadable_rows() -> Vec<Unreadable> {
    vec![
        Unreadable {
            name: "no-file",
            text: None,
        },
        Unreadable {
            name: "unknown-outcome",
            text: Some("---\noutcome: done\nchanged: []\nat: 2026-11-21T10:00:00.000Z\n---\n"),
        },
        Unreadable {
            name: "changed-not-a-list",
            text: Some(
                "---\noutcome: ready\nchanged: proposal.md\nat: 2026-11-21T10:00:00.000Z\n---\n",
            ),
        },
        Unreadable {
            name: "no-at",
            text: Some("---\noutcome: ready\nchanged: []\n---\n"),
        },
        Unreadable {
            name: "bad-frontmatter",
            text: Some("---\noutcome: [\n---\n"),
        },
    ]
}

/// Texts that must not read as a plan-run record.
#[test]
fn unreadable_records_give_none() {
    for row in unreadable_rows() {
        let folder = scratch("unreadable", row.name);
        if let Some(text) = row.text {
            write_record(&folder, text);
        }
        assert_eq!(
            read_plan_run_record(&folder),
            None,
            "{} must not read",
            row.name
        );
    }
}

/// One row of "The planner run that counts".
struct LiveRow {
    /// The scratch row's name and its expectation's label.
    name: &'static str,
    /// The record to write, or `None` for no record.
    record: Option<PlanRunRecord>,
    /// Whether the folder holds `.run/approved`.
    approved: bool,
    /// Whether the folder's seal is the record's hash, for a finished record.
    current_hash: bool,
}

/// The rows of "The planner run that counts", with pid 4242 live.
fn live_rows() -> Vec<LiveRow> {
    let interrupted = || Some(String::from("interrupted: the planner process stopped"));
    vec![
        LiveRow {
            name: "no-record",
            record: None,
            approved: false,
            current_hash: false,
        },
        LiveRow {
            name: "live-pid",
            record: Some(running_record(Some(4242))),
            approved: false,
            current_hash: false,
        },
        LiveRow {
            name: "dead-pid",
            record: Some(running_record(Some(4243))),
            approved: false,
            current_hash: false,
        },
        LiveRow {
            name: "no-pid",
            record: Some(running_record(None)),
            approved: false,
            current_hash: false,
        },
        LiveRow {
            name: "ready-current",
            record: Some(finished_record(AutoSteerOutcome::Ready, interrupted())),
            approved: false,
            current_hash: true,
        },
        LiveRow {
            name: "ready-stale",
            record: Some(finished_record(AutoSteerOutcome::Ready, interrupted())),
            approved: false,
            current_hash: false,
        },
        LiveRow {
            name: "approved",
            record: Some(running_record(Some(4242))),
            approved: true,
            current_hash: false,
        },
    ]
}

/// A `running` record at the scenario's time, with the given pid.
fn running_record(pid: Option<u32>) -> PlanRunRecord {
    PlanRunRecord {
        outcome: AutoSteerOutcome::Running,
        changed: vec![String::from("proposal.md")],
        at: String::from("2026-11-21T10:00:00.000Z"),
        pid,
        hash: None,
        detail: None,
    }
}

/// A finished `ready` record with the scenario's changed paths and detail.
fn finished_record(outcome: AutoSteerOutcome, detail: Option<String>) -> PlanRunRecord {
    PlanRunRecord {
        outcome,
        changed: vec![String::from("proposal.md")],
        at: String::from("2026-11-21T10:30:00.000Z"),
        pid: None,
        hash: None,
        detail,
    }
}

/// The planner run that counts for an unapproved change.
#[test]
fn planner_run_that_counts() {
    for row in live_rows() {
        let folder = scratch("counts", row.name);
        fs::write(folder.join("proposal.md"), "ship it\n").expect("write proposal.md");
        let seal = change_folder_seal(&folder).expect("seal the folder");
        let mut record = row.record;
        if let Some(record) = &mut record {
            if record.outcome != AutoSteerOutcome::Running {
                record.hash = Some(if row.current_hash {
                    seal.as_str().to_owned()
                } else {
                    String::from("sha256:elsewhere")
                });
            }
            write_plan_run(&folder, record).expect("write the record");
        }
        if row.approved {
            fs::write(folder.join(".run/approved"), seal.as_str()).expect("write the approval");
        }

        let proc_root = scratch("counts", "proc");
        fs::create_dir_all(proc_root.join("4242")).expect("create the live proc folder");

        let expected = expected_live(row.approved, row.current_hash, record.clone());
        assert_eq!(
            read_plan_run(&folder, &proc_root),
            expected,
            "{} must give its run",
            row.name
        );
    }
}

/// The record `read_plan_run` must give for one live row.
fn expected_live(
    approved: bool,
    current_hash: bool,
    record: Option<PlanRunRecord>,
) -> Option<PlanRunRecord> {
    if approved {
        return None;
    }
    match record {
        Some(record) if record.outcome == AutoSteerOutcome::Running => {
            if record.pid == Some(4242) {
                Some(record)
            } else {
                let mut failed = record.clone();
                failed.outcome = AutoSteerOutcome::Failed;
                failed.pid = None;
                failed.detail = Some(String::from("interrupted: the planner process stopped"));
                Some(failed)
            }
        }
        Some(record) if current_hash => Some(record),
        None | Some(_) => None,
    }
}

/// The seal of an approved folder's record still counts nothing.
#[test]
fn approved_folder_ignores_its_record() {
    let folder = scratch("approved", "with-record");
    write_plan_run(&folder, &running_record(Some(4242))).expect("write the record");
    fs::write(folder.join(".run/approved"), "sha256:aa\n").expect("write the approval");
    let proc_root = scratch("approved", "proc");
    fs::create_dir_all(proc_root.join("4242")).expect("create the live proc folder");
    assert_eq!(read_plan_run(&folder, &proc_root), None);
}

/// Every outcome reads back as itself.
#[test]
fn every_outcome_reads_back() {
    for outcome in AutoSteerOutcome::ALL {
        let folder = scratch("outcomes", outcome.as_str());
        let record = PlanRunRecord {
            outcome,
            changed: Vec::new(),
            at: String::from("2026-11-21T10:00:00.000Z"),
            pid: (outcome == AutoSteerOutcome::Running).then_some(7),
            hash: None,
            detail: None,
        };
        write_plan_run(&folder, &record).expect("write the record");
        assert_eq!(read_plan_run_record(&folder), Some(record));
    }
}

/// A wrong-typed `pid` or `hash` is left out, and the record still reads.
#[test]
fn wrong_typed_fields_are_left_out() {
    let folder = scratch("fields", "wrong-types");
    write_record(
        &folder,
        "---\noutcome: ready\nchanged: []\nat: 2026-11-21T10:00:00.000Z\npid: \"4242\"\nhash: 5\n---\n",
    );
    let record = read_plan_run_record(&folder).expect("the record reads");
    assert_eq!(record.pid, None);
    assert_eq!(record.hash, None);
    assert_eq!(record.detail, None);
}

/// A whitespace body has no detail, and one trailing newline is removed.
#[test]
fn detail_body_rules() {
    let rows = [
        ("blank", "  \n", None),
        ("newline", "line\n", Some("line")),
        ("no-newline", "line", Some("line")),
        ("two-newlines", "line\n\n", Some("line\n")),
    ];
    for (name, body, expected) in rows {
        let folder = scratch("detail", name);
        write_record(
            &folder,
            &format!(
                "---\noutcome: failed\nchanged: []\nat: 2026-11-21T10:00:00.000Z\n---\n{body}"
            ),
        );
        assert_eq!(
            read_plan_run_record(&folder).and_then(|record| record.detail),
            expected.map(str::to_owned),
            "{name} must give its detail"
        );
    }
}

/// Values TypeScript's yaml package quotes stay quoted, and plain ones stay plain.
#[test]
fn scalar_values_match_yaml() {
    let rows = [
        ("spaces", "a b.md", "a b.md"),
        ("empty", "", "\"\""),
        ("bool", "true", "\"true\""),
        ("dash", "- dash", "\"- dash\""),
        ("hash", "#tag", "\"#tag\""),
        ("colon", "a:b", "a:b"),
        ("colon-space", "a: b", "\"a: b\""),
        ("inf", ".inf", "\".inf\""),
        ("number", "123", "\"123\""),
        ("float", "1.5", "\"1.5\""),
        ("hex", "0x1f", "\"0x1f\""),
        ("radix-empty", "0x", "0x"),
        ("octal-empty", "0o", "0o"),
        ("octal-empty-digit", "0o8", "0o8"),
        ("control", "a\u{1}b", "\"a\\x01b\""),
    ];
    for (name, path, written) in rows {
        let folder = scratch("scalar", name);
        let record = PlanRunRecord {
            outcome: AutoSteerOutcome::Ready,
            changed: vec![String::from(path)],
            at: String::from("2026-11-21T10:30:00.000Z"),
            pid: None,
            hash: Some(String::from("sha256:ab")),
            detail: None,
        };
        write_plan_run(&folder, &record).expect("write the record");
        let expected = format!(
            "---\noutcome: ready\nchanged:\n  - {written}\nat: 2026-11-21T10:30:00.000Z\nhash: sha256:ab\n---\n"
        );
        assert_eq!(
            fs::read_to_string(folder.join(".run/plan-run.md")).expect("read the written record"),
            expected,
            "{name} must match yaml"
        );
        assert_eq!(read_plan_run_record(&folder), Some(record));
    }
}
