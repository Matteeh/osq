//! Proves when a change reached each step, and where it stopped, are read.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{StepTimes, TaskStop, read_change_times, read_step_times};

/// The change stream's first approval at 03:00 of a plan last edited at 02:30.
const FIRST: &str = r#"{"type":"approved","timestamp":"2026-10-01T03:00:00.000Z","data":{"hash":"sha256:a","targets":[],"planEditedAt":"2026-10-01T02:30:00.000Z"}}"#;

/// A fresh scratch change folder holding `files`.
fn change(name: &str, files: &[(&str, String)]) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("reading_step_times")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the scratch change folder is created");
    for (relative, text) in files {
        let path = folder.join(relative);
        fs::create_dir_all(path.parent().expect("the file has a parent"))
            .expect("the parent is made");
        fs::write(path, text).expect("the file is written");
    }
    folder
}

/// One event line at `hour` with `data`.
fn event(kind: &str, hour: &str, data: &str) -> String {
    format!(r#"{{"type":"{kind}","timestamp":"2026-10-01T{hour}:00.000Z","data":{data}}}"#)
}

/// The text of one time of the fixtures' day.
fn time(hour: &str) -> String {
    format!("2026-10-01T{hour}:00.000Z")
}

/// The approval marker every approved row holds.
fn approved() -> (&'static str, String) {
    (".run/approved", "sha256:a\n".to_owned())
}

/// A manifest that approved the change at `hour`.
fn manifest(hour: &str) -> (&'static str, String) {
    (
        ".run/manifest.json",
        format!(r#"{{"approvedAt":"2026-10-01T{hour}:00.000Z"}}"#),
    )
}

/// The lines of one stream as a file's text.
fn stream(lines: &[String]) -> String {
    format!("{}\n", lines.join("\n"))
}

/// Proves every row of "Steps of a change".
///
/// Covers: rust-storage/steps-of-a-change
#[test]
fn steps_of_a_change() {
    let full = change(
        "full",
        &[
            approved(),
            (
                ".run/events/change.jsonl",
                stream(&[
                    FIRST.to_owned(),
                    event(
                        "approved",
                        "05:30",
                        r#"{"hash":"sha256:b","targets":["2"]}"#,
                    ),
                    event("archived", "08:00", "{}"),
                ]),
            ),
            (
                ".run/events/2.jsonl",
                stream(&[
                    event("started", "05:00", "{}"),
                    event("dead", "05:10", r#"{"reason":"blocked"}"#),
                    event("started", "05:40", "{}"),
                    event("done", "06:00", "{}"),
                ]),
            ),
            (
                ".run/events/1.jsonl",
                stream(&[
                    event("started", "04:00", "{}"),
                    event("dead", "04:10", r#"{"reason":"verify_red"}"#),
                    event("dead", "04:20", "{}"),
                    "not json".to_owned(),
                    event("started", "04:30", "{}"),
                    event("done", "04:40", "{}"),
                ]),
            ),
            (
                ".run/events/validator.jsonl",
                stream(&[
                    event("started", "01:00", "{}"),
                    event("done", "09:00", "{}"),
                ]),
            ),
        ],
    );
    let stop = |task: &str, reason: &str, hour: &str| TaskStop {
        task: task.to_owned(),
        reason: reason.to_owned(),
        at: time(hour),
    };
    assert_eq!(
        read_step_times(&full),
        StepTimes {
            planned: Some(time("02:30")),
            approved: Some(time("03:00")),
            started: Some(time("04:00")),
            built: Some(time("06:00")),
            archived: Some(time("08:00")),
            stops: vec![
                stop("1", "verify_red", "04:10"),
                stop("2", "blocked", "05:10")
            ],
        }
    );
    assert_eq!(
        read_step_times(&change("empty", &[])),
        StepTimes::default(),
        "nothing recorded"
    );
}

/// Proves every row of "Planned and approved times".
///
/// Covers: rust-storage/planned-and-approved-times
#[test]
fn planned_and_approved_times() {
    let ready = |hours: &[&str]| {
        let mut lines = vec![event("plan_started", "00:30", "{}")];
        lines.extend(hours.iter().map(|hour| event("plan_ready", hour, "{}")));
        (".run/plan.jsonl", stream(&lines))
    };
    let started = |hour: &str| {
        (
            ".run/events/1.jsonl",
            stream(&[event("started", hour, "{}")]),
        )
    };
    let own = |line: &str| (".run/events/change.jsonl", format!("{line}\n"));
    let unreadable = FIRST.replace("2026-10-01T02:30:00.000Z", "soon");
    let rows = [
        (
            "event",
            vec![approved(), own(FIRST)],
            Some(time("02:30")),
            Some(time("03:00")),
        ),
        (
            "ready before the approval",
            vec![
                approved(),
                manifest("03:00"),
                ready(&["01:00", "02:00", "03:30"]),
            ],
            Some(time("02:00")),
            Some(time("03:00")),
        ),
        (
            "ready at the approval",
            vec![approved(), manifest("03:00"), ready(&["03:00"])],
            Some(time("03:00")),
            Some(time("03:00")),
        ),
        (
            "an edit time that does not read",
            vec![approved(), own(&unreadable), ready(&["02:00"])],
            Some(time("02:00")),
            Some(time("03:00")),
        ),
        (
            "approved again after the first start",
            vec![
                approved(),
                manifest("03:00"),
                ready(&["02:00"]),
                started("02:30"),
            ],
            None,
            None,
        ),
        (
            "approved as the first start",
            vec![approved(), manifest("03:00"), started("03:00")],
            None,
            Some(time("03:00")),
        ),
        ("no marker", vec![own(FIRST)], None, None),
    ];
    for (name, files, planned, approved) in rows {
        let times = read_step_times(&change(name, &files));
        assert_eq!(times.planned, planned, "{name}: planned");
        assert_eq!(times.approved, approved, "{name}: approved");
    }
}

/// Proves the approval event is used only without a manifest's time.
///
/// Covers: rust-storage/times-of-a-change
#[test]
fn approval_from_the_first_event() {
    let steered = event(
        "approved",
        "02:00",
        r#"{"hash":"sha256:b","targets":["1"]}"#,
    );
    let own = (
        ".run/events/change.jsonl",
        stream(&[steered.clone(), FIRST.to_owned()]),
    );
    let rows = [
        ("own", vec![approved(), own.clone()], Some(time("03:00"))),
        (
            "own-manifest",
            vec![approved(), own, manifest("02:15")],
            Some(time("02:15")),
        ),
        (
            "own-steered",
            vec![approved(), (".run/events/change.jsonl", stream(&[steered]))],
            None,
        ),
    ];
    for (name, files, expected) in rows {
        assert_eq!(
            read_change_times(&change(name, &files)).approved,
            expected,
            "{name}"
        );
    }
}
