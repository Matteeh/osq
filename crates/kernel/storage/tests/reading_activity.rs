//! Proves stream activity, planning sessions and change times storage reads.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{
    ChangeTimes, PlanningEnd, PlanningSession, StreamActivity, TokenUse, planning_token_models,
    read_change_times, read_planning_sessions, read_stream_activity,
};

/// A fresh scratch change folder under `CARGO_TARGET_TMPDIR`.
fn scratch(test: &str, name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("reading_activity")
        .join(test)
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the scratch change folder is created");
    folder
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent")).expect("the parent is made");
    fs::write(path, text).expect("the file is written");
}

/// One event line with the given type, timestamp and data JSON.
fn event(kind: &str, timestamp: &str, data: &str) -> String {
    format!("{{\"type\":\"{kind}\",\"timestamp\":\"{timestamp}\",\"data\":{data}}}")
}

/// Writes a stream of event lines to the scratch folder.
fn write_stream(folder: &Path, stream: &str, lines: &[String]) {
    let text = if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", lines.join("\n"))
    };
    write(
        &folder.join(".run/events").join(format!("{stream}.jsonl")),
        &text,
    );
}

/// Proves the "Streams of a change" scenario.
///
/// Covers: rust-storage/streams-of-a-change
#[test]
fn streams_of_a_change() {
    let folder = scratch("streams_of_a_change", "folder");
    let started = event("started", "2026-01-01T00:00:00.000Z", "{}");
    write_stream(
        &folder,
        "10",
        &["not json".to_owned(), String::new(), started.clone()],
    );
    write_stream(
        &folder,
        "2",
        &["not json".to_owned(), String::new(), started.clone()],
    );
    write_stream(&folder, "validator", &[started]);
    write_stream(&folder, "change", &[]);
    write(
        &folder.join(".run/events/3.txt"),
        "{\"type\":\"started\",\"data\":{}}\n",
    );
    let activities = read_stream_activity(&folder);
    let names: Vec<&str> = activities
        .iter()
        .map(|activity| activity.stream.as_str())
        .collect();
    assert_eq!(names, vec!["2", "10", "change", "validator"]);
    let tasks: Vec<bool> = activities.iter().map(StreamActivity::is_task).collect();
    assert_eq!(tasks, vec![true, true, false, false]);
    let attempts: Vec<u64> = activities
        .iter()
        .map(|activity| activity.attempts)
        .collect();
    assert_eq!(attempts, vec![1, 1, 0, 1]);
    let empty = scratch("streams_of_a_change", "empty");
    assert_eq!(read_stream_activity(&empty), Vec::<StreamActivity>::new());
}

/// Proves the "Activity of a stream" scenario.
///
/// Covers: rust-storage/activity-of-a-stream
#[test]
fn activity_of_a_stream() {
    let folder = scratch("activity_of_a_stream", "stream");
    let lines = vec![
        event("tokens", "2026-01-01T02:59:59.000Z", "{\"cost\":4}"),
        event(
            "measures",
            "2026-01-01T03:00:00.000Z",
            "{\"phase\":\"start\"}",
        ),
        event("started", "2026-01-01T03:00:01.000Z", "{}"),
        event("tokens", "2026-01-01T03:00:02.000Z", "{\"cost\":0.25}"),
        event("done", "2026-01-01T03:00:03.000Z", "{}"),
        event(
            "measures",
            "2026-01-01T03:02:00.500Z",
            "{\"phase\":\"end\"}",
        ),
        event("started", "2026-01-01T03:02:01.000Z", "{}"),
    ];
    write_stream(&folder, "1", &lines);
    let activities = read_stream_activity(&folder);
    let activity = &activities[0];
    assert_eq!(activity.attempts, 2);
    assert!(activity.first_attempt_pass);
    assert_eq!(activity.costs, vec![4.0, 0.25]);
    assert_eq!(activity.cost_reported_attempts, 1);
    assert_eq!(activity.measured_ms, Some(120_500));
}

/// One event's type and timestamp in a table row.
type TimedEvent = (&'static str, &'static str);

/// One row of the "Time of a stream" table.
type TimeRow = (&'static str, &'static [TimedEvent], Option<i64>);

/// One row of the "Tokens of an event" table.
type TokenRow = (&'static str, &'static str, [f64; 5]);

/// Proves every row of the "Time of a stream" table.
///
/// Covers: rust-storage/time-of-a-stream
#[test]
fn time_of_a_stream() {
    let rows: [TimeRow; 6] = [
        (
            "first-start-to-last-exit",
            &[
                ("verify_ran", "2026-01-01T02:00:00.000Z"),
                ("started", "2026-01-01T03:00:00.000Z"),
                ("exited", "2026-01-01T03:01:00.000Z"),
                ("started", "2026-01-01T03:05:00.000Z"),
                ("exited", "2026-01-01T03:06:00.250Z"),
                ("done", "2026-01-01T04:00:00.000Z"),
            ],
            Some(360_250),
        ),
        (
            "earliest-to-latest-without-exit",
            &[
                ("started", "2026-01-01T03:00:00.000Z"),
                ("done", "2026-01-01T03:02:00.000Z"),
                ("verify_ran", "2026-01-01T02:59:00.000Z"),
            ],
            Some(180_000),
        ),
        (
            "exit-before-start",
            &[
                ("exited", "2026-01-01T03:00:00.000Z"),
                ("started", "2026-01-01T03:01:00.000Z"),
            ],
            Some(60_000),
        ),
        (
            "zero-time-gives-none",
            &[
                ("started", "2026-01-01T03:00:00.000Z"),
                ("exited", "2026-01-01T03:00:00.000Z"),
                ("done", "2026-01-01T03:09:00.000Z"),
            ],
            None,
        ),
        (
            "one-event-gives-none",
            &[("started", "2026-01-01T03:00:00.000Z")],
            None,
        ),
        ("unreadable-time-gives-none", &[("started", "soon")], None),
    ];
    for (name, events, expected) in rows {
        let folder = scratch("time_of_a_stream", name);
        let lines: Vec<String> = events
            .iter()
            .map(|(kind, timestamp)| event(kind, timestamp, "{}"))
            .collect();
        write_stream(&folder, "1", &lines);
        let activity = &read_stream_activity(&folder)[0];
        assert_eq!(activity.elapsed_ms, expected, "{name}");
    }
}

/// Proves every row of the "Tokens of an event" table.
///
/// Covers: rust-storage/tokens-of-an-event
#[test]
fn tokens_of_an_event() {
    let rows: [TokenRow; 8] = [
        (
            "plain",
            r#"{"input":5,"cached_input":3,"output":2,"reasoning":1}"#,
            [5.0, 3.0, 2.0, 1.0, 11.0],
        ),
        (
            "alternate-members-total",
            r#"{"input_tokens":5,"cache_read_tokens":3,"output_tokens":2,"thinking_tokens":1,"total":7}"#,
            [5.0, 3.0, 2.0, 1.0, 7.0],
        ),
        (
            "prompt-candidate-reasoning",
            r#"{"promptTokens":5,"candidateTokens":2,"reasoningTokens":1,"totalTokens":20}"#,
            [5.0, 12.0, 2.0, 1.0, 20.0],
        ),
        (
            "clamped-cache",
            r#"{"prompt":5,"candidate":2,"totalTokens":6}"#,
            [5.0, 0.0, 2.0, 0.0, 6.0],
        ),
        (
            "null-then-prompt",
            r#"{"input":null,"prompt":5,"completionTokens":2,"cachedTokens":4}"#,
            [5.0, 4.0, 2.0, 0.0, 11.0],
        ),
        (
            "numeric-cache",
            r#"{"input":5,"cache":4}"#,
            [5.0, 4.0, 0.0, 0.0, 9.0],
        ),
        (
            "cache-read-object",
            r#"{"input":5,"cache":{"read":4,"write":9}}"#,
            [5.0, 4.0, 0.0, 0.0, 9.0],
        ),
        (
            "string-input-ignored",
            r#"{"input":"5","output":1}"#,
            [0.0, 0.0, 1.0, 0.0, 1.0],
        ),
    ];
    for (name, data, counts) in rows {
        let folder = scratch("tokens_of_an_event", name);
        write_stream(
            &folder,
            "1",
            &[event("tokens", "2026-01-01T00:00:00.000Z", data)],
        );
        let token = &read_stream_activity(&folder)[0].tokens[0];
        let expected = TokenUse {
            harness: String::new(),
            model: None,
            input: counts[0],
            cached_input: counts[1],
            output: counts[2],
            reasoning: counts[3],
            total: counts[4],
        };
        assert_eq!(token, &expected, "{name}");
    }
}

/// Builds an expected token use.
fn token(
    harness: &str,
    model: Option<&str>,
    input: f64,
    cached_input: f64,
    output: f64,
    reasoning: f64,
    total: f64,
) -> TokenUse {
    TokenUse {
        harness: harness.to_owned(),
        model: model.map(ToOwned::to_owned),
        input,
        cached_input,
        output,
        reasoning,
        total,
    }
}

/// Proves the "Tokens by model" scenario.
///
/// Covers: rust-storage/tokens-by-model
#[test]
fn tokens_by_model() {
    let folder = scratch("tokens_by_model", "stream");
    let lines = vec![
        event("tokens", "2026-01-01T00:00:00.000Z", "{\"input\":1}"),
        event(
            "started",
            "2026-01-01T00:00:01.000Z",
            "{\"harness\":\"pi\",\"model\":\"a\"}",
        ),
        event("tokens", "2026-01-01T00:00:02.000Z", "{\"input\":1}"),
        event(
            "tokens",
            "2026-01-01T00:00:03.000Z",
            "{\"input\":2,\"output\":3,\"cached_input\":4,\"reasoning\":5}",
        ),
        event(
            "tokens",
            "2026-01-01T00:00:04.000Z",
            "{\"input\":1,\"harness\":\"agy\",\"model\":\"b\"}",
        ),
        event(
            "tokens",
            "2026-01-01T00:00:05.000Z",
            "{\"input\":1,\"harness\":\"\",\"model\":null}",
        ),
        event(
            "tokens",
            "2026-01-01T00:00:06.000Z",
            "{\"input\":1,\"model\":\"\"}",
        ),
        event("started", "2026-01-01T00:00:07.000Z", "{\"model\":\"\"}"),
        event("tokens", "2026-01-01T00:00:08.000Z", "{\"input\":1}"),
    ];
    write_stream(&folder, "1", &lines);
    let tokens = read_stream_activity(&folder)[0].tokens.clone();
    assert_eq!(
        tokens,
        vec![
            token("", None, 1.0, 0.0, 0.0, 0.0, 1.0),
            token("pi", Some("a"), 4.0, 4.0, 3.0, 5.0, 16.0),
            token("agy", Some("b"), 1.0, 0.0, 0.0, 0.0, 1.0),
            token("pi", None, 2.0, 0.0, 0.0, 0.0, 2.0),
        ]
    );
}

/// One `plan.jsonl` line with the given type, session, timestamp and data.
fn plan_line(kind: &str, id: &str, timestamp: &str, data: &str) -> String {
    format!(
        "{{\"type\":\"{kind}\",\"sessionId\":\"{id}\",\"timestamp\":\"{timestamp}\",\"data\":{data}}}"
    )
}

/// The lines of the "Sessions of a plan record" scenario.
fn plan_session_lines() -> Vec<String> {
    vec![
        plan_line(
            "plan_exited",
            "orphan",
            "2026-01-01T00:00:00.000Z",
            "{\"wallSeconds\":1}",
        ),
        plan_line(
            "plan_started",
            "late",
            "2026-01-01T00:00:03.000Z",
            "{\"harness\":\"claude\",\"model\":\"\"}",
        ),
        plan_line(
            "plan_started",
            "early",
            "2026-01-01T00:00:02.000Z",
            "{\"harness\":\"codex\",\"model\":\"m\"}",
        ),
        plan_line(
            "plan_started",
            "early",
            "2026-01-01T00:00:01.000Z",
            "{\"harness\":\"pi\",\"model\":\"ignored\"}",
        ),
        plan_line(
            "plan_exited",
            "early",
            "2026-01-01T00:00:05.000Z",
            "{\"wallSeconds\":60.5,\"usage\":{\"inputTokens\":1,\"outputTokens\":2,\"cachedTokens\":3,\"reasoningTokens\":4,\"cost\":0.5}}",
        ),
        plan_line(
            "plan_exited",
            "early",
            "2026-01-01T00:00:06.000Z",
            "{\"wallSeconds\":99,\"usage\":{\"inputTokens\":9}}",
        ),
        plan_line("plan_started", "odd", "2026-01-01T00:00:04.000Z", "{}"),
        plan_line(
            "plan_exited",
            "odd",
            "2026-01-01T00:00:07.000Z",
            "{\"wallSeconds\":-1,\"usage\":{\"cost\":\"1\"}}",
        ),
        String::from(
            "{\"type\":\"plan_started\",\"timestamp\":\"2026-01-01T00:00:09.000Z\",\"data\":{}}",
        ),
        String::from("{\"type\":\"plan_started\",\"sessionId\":\"notime\",\"data\":{}}"),
        plan_line("plan_ready", "ready", "2026-01-01T00:00:10.000Z", "{}"),
        String::from("not json"),
        String::new(),
    ]
}

/// Proves the "Sessions of a plan record" scenario.
///
/// Covers: rust-storage/sessions-of-a-plan-record
#[test]
fn sessions_of_a_plan_record() {
    let folder = scratch("sessions_of_a_plan_record", "change");
    let lines = plan_session_lines();
    write(
        &folder.join(".run/plan.jsonl"),
        &format!("{}\n", lines.join("\n")),
    );
    let sessions = read_planning_sessions(&folder);
    let early = PlanningEnd {
        wall_seconds: 60.5,
        input: Some(1.0),
        output: Some(2.0),
        cached: Some(3.0),
        reasoning: Some(4.0),
        cost: Some(0.5),
    };
    let odd = PlanningEnd {
        wall_seconds: 0.0,
        input: None,
        output: None,
        cached: None,
        reasoning: None,
        cost: None,
    };
    assert_eq!(
        sessions,
        vec![
            PlanningSession {
                harness: String::from("codex"),
                model: Some(String::from("m")),
                ended: Some(early),
            },
            PlanningSession {
                harness: String::from("claude"),
                model: None,
                ended: None,
            },
            PlanningSession {
                harness: String::new(),
                model: None,
                ended: Some(odd),
            },
        ]
    );
    let empty = scratch("sessions_of_a_plan_record", "none");
    assert_eq!(
        read_planning_sessions(&empty),
        Vec::<PlanningSession>::new()
    );
}

/// One change stream event's kind and time.
type ChangeEvent = (&'static str, &'static str);

/// One row of the "Times of a change" table.
struct TimesRow {
    /// The scratch folder's name.
    name: &'static str,
    /// The brief to write, or none.
    brief: Option<&'static str>,
    /// The manifest to write, or none.
    manifest: Option<&'static str>,
    /// Whether `.run/approved` exists.
    approved: bool,
    /// The `change.jsonl` events, kind and time.
    events: &'static [ChangeEvent],
    /// The created, approved and archived times expected.
    expected: [Option<&'static str>; 3],
}

/// The manifest the table uses when its row does not say otherwise.
const DEFAULT_MANIFEST: &str =
    r#"{"createdAt":"2026-10-01T02:00:00.000Z","approvedAt":"2026-10-01T02:00:00.000Z"}"#;

/// The rows of the "Times of a change" table.
fn times_rows() -> [TimesRow; 5] {
    [
        TimesRow {
            name: "all-files",
            brief: Some("---\ndate: 2026-10-01\n---\n"),
            manifest: Some(DEFAULT_MANIFEST),
            approved: true,
            events: &[
                ("archived", "2026-10-01T05:00:00.000Z"),
                ("archived", "2026-10-01T06:00:00.000Z"),
                ("archived", "soon"),
                ("landed", "2026-10-01T07:00:00.000Z"),
            ],
            expected: [
                Some("2026-10-01"),
                Some("2026-10-01T02:00:00.000Z"),
                Some("2026-10-01T06:00:00.000Z"),
            ],
        },
        TimesRow {
            name: "manifest-and-approval",
            brief: None,
            manifest: Some(DEFAULT_MANIFEST),
            approved: true,
            events: &[],
            expected: [
                Some("2026-10-01T02:00:00.000Z"),
                Some("2026-10-01T02:00:00.000Z"),
                None,
            ],
        },
        TimesRow {
            name: "manifest-only",
            brief: None,
            manifest: Some(DEFAULT_MANIFEST),
            approved: false,
            events: &[],
            expected: [Some("2026-10-01T02:00:00.000Z"), None, None],
        },
        TimesRow {
            name: "unreadable-times",
            brief: Some("---\ndate: \"   \"\n---\n"),
            manifest: Some(r#"{"createdAt":"soon","approvedAt":"soon"}"#),
            approved: true,
            events: &[],
            expected: [None, None, None],
        },
        TimesRow {
            name: "nothing",
            brief: None,
            manifest: None,
            approved: false,
            events: &[],
            expected: [None, None, None],
        },
    ]
}

/// Proves every row of the "Times of a change" table.
///
/// Covers: rust-storage/times-of-a-change
#[test]
fn times_of_a_change() {
    for row in times_rows() {
        let folder = scratch("times_of_a_change", row.name);
        if let Some(brief) = row.brief {
            write(&folder.join("brief.md"), brief);
        }
        if let Some(manifest) = row.manifest {
            write(&folder.join(".run/manifest.json"), manifest);
        }
        if row.approved {
            write(&folder.join(".run/approved"), "");
        }
        if !row.events.is_empty() {
            let lines: Vec<String> = row
                .events
                .iter()
                .map(|(kind, timestamp)| event(kind, timestamp, "{}"))
                .collect();
            write(
                &folder.join(".run/events/change.jsonl"),
                &format!("{}\n", lines.join("\n")),
            );
        }
        let expected = ChangeTimes {
            created: row.expected[0].map(ToOwned::to_owned),
            approved: row.expected[1].map(ToOwned::to_owned),
            archived: row.expected[2].map(ToOwned::to_owned),
        };
        assert_eq!(read_change_times(&folder), expected, "{}", row.name);
    }
}

/// Proves brief dates trim, fall back and manifests decode field by field.
///
/// Covers: rust-storage/times-of-a-change
#[test]
fn change_time_edges() {
    let folder = scratch("change_time_edges", "trimmed-brief");
    write(
        &folder.join("brief.md"),
        "---\ndate: \" 2026-10-02 \"\n---\n",
    );
    write(&folder.join(".run/manifest.json"), "not json");
    assert_eq!(
        read_change_times(&folder),
        ChangeTimes {
            created: Some(String::from("2026-10-02")),
            approved: None,
            archived: None,
        }
    );
    let folder = scratch("change_time_edges", "blank-date-fallback");
    write(&folder.join("brief.md"), "---\ndate: \"  \"\n---\n");
    write(&folder.join(".run/manifest.json"), DEFAULT_MANIFEST);
    assert_eq!(
        read_change_times(&folder),
        ChangeTimes {
            created: Some(String::from("2026-10-01T02:00:00.000Z")),
            approved: None,
            archived: None,
        }
    );
    let folder = scratch("change_time_edges", "invalid-created");
    write(
        &folder.join(".run/manifest.json"),
        r#"{"createdAt":"soon","approvedAt":"2026-10-01T02:00:00.000Z"}"#,
    );
    write(&folder.join(".run/approved"), "");
    assert_eq!(
        read_change_times(&folder),
        ChangeTimes {
            created: None,
            approved: Some(String::from("2026-10-01T02:00:00.000Z")),
            archived: None,
        }
    );
    let folder = scratch("change_time_edges", "non-object-manifest");
    write(&folder.join(".run/manifest.json"), "[]");
    write(&folder.join(".run/approved"), "");
    assert_eq!(read_change_times(&folder), ChangeTimes::default());
}

/// Proves planning exits filter each usage field and record shape.
///
/// Covers: rust-storage/sessions-of-a-plan-record
#[test]
fn planning_session_edges() {
    let folder = scratch("planning_session_edges", "change");
    let lines = [
        plan_line(
            "plan_started",
            "s1",
            "2026-01-01T00:00:00.000Z",
            "{\"harness\":7,\"model\":9}",
        ),
        plan_line(
            "plan_exited",
            "s1",
            "2026-01-01T00:00:01.000Z",
            "{\"wallSeconds\":\"soon\",\"usage\":{\"inputTokens\":-1,\"outputTokens\":0,\"cachedTokens\":\"2\",\"reasoningTokens\":3,\"cost\":-0.5}}",
        ),
        plan_line(
            "plan_exited",
            "s2",
            "2026-01-01T00:00:02.000Z",
            "{\"usage\":[]}",
        ),
        String::from(
            "{\"type\":\"plan_started\",\"sessionId\":\"s2\",\"timestamp\":\"2026-01-01T00:00:02.000Z\",\"data\":[]}",
        ),
    ];
    write(
        &folder.join(".run/plan.jsonl"),
        &format!("{}\n", lines.join("\n")),
    );
    assert_eq!(
        read_planning_sessions(&folder),
        vec![PlanningSession {
            harness: String::new(),
            model: None,
            ended: Some(PlanningEnd {
                wall_seconds: 0.0,
                input: None,
                output: Some(0.0),
                cached: None,
                reasoning: Some(3.0),
                cost: None,
            }),
        }]
    );
}

/// Proves planning token models rejects every malformed slice field.
///
/// Covers: rust-storage/planning-token-models-of-a-folder
#[test]
fn planning_slice_validation_edges() {
    let slice =
        "\"start\":\"a\",\"end\":\"b\",\"approvedAt\":\"c\",\"turns\":1,\"activeMinutes\":2";
    let invalid = [
        r#"{"slice":{"start":"","end":"b","approvedAt":"c","turns":1,"activeMinutes":2,"tokens":{"input":3}}}"#
            .to_owned(),
        r#"{"slice":{"start":"a","end":"","approvedAt":"c","turns":1,"activeMinutes":2,"tokens":{"input":3}}}"#
            .to_owned(),
        r#"{"slice":{"start":"a","end":"b","approvedAt":"c","turns":-1,"activeMinutes":2,"tokens":{"input":3}}}"#
            .to_owned(),
        r#"{"slice":{"start":"a","end":"b","approvedAt":"c","turns":1,"activeMinutes":-1,"tokens":{"input":3}}}"#
            .to_owned(),
        format!("{{\"slice\":{{{slice},\"tokens\":3}}}}"),
        format!("{{\"slice\":{{{slice},\"tokens\":{{\"input\":3}},\"costSource\":7}}}}"),
        String::from("{\"slice\":[]}"),
    ];
    for (index, data) in invalid.iter().enumerate() {
        let folder = scratch("planning_slice_validation_edges", &index.to_string());
        let lines = [
            plan_line(
                "plan_started",
                "s1",
                "2026-01-01T00:00:00.000Z",
                "{\"model\":\"m\"}",
            ),
            plan_line("plan_exited", "s1", "2026-01-01T00:00:01.000Z", data),
        ];
        write(
            &folder.join(".run/plan.jsonl"),
            &format!("{}\n", lines.join("\n")),
        );
        assert_eq!(
            planning_token_models(&folder),
            Vec::<String>::new(),
            "{data}"
        );
    }
}

/// Proves stream names that are not plain numbers are ordered after tasks.
///
/// Covers: rust-storage/streams-of-a-change
#[test]
fn stream_name_edges() {
    let folder = scratch("stream_name_edges", "folder");
    for name in ["1a", ".jsonl", "02", "2"] {
        let stream = name.strip_suffix(".jsonl").unwrap_or(name);
        write_stream(&folder, stream, &[]);
    }
    let activities = read_stream_activity(&folder);
    let names: Vec<&str> = activities
        .iter()
        .map(|activity| activity.stream.as_str())
        .collect();
    assert_eq!(names, vec!["02", "2", "", "1a"]);
    let tasks: Vec<bool> = activities.iter().map(StreamActivity::is_task).collect();
    assert_eq!(tasks, vec![true, true, false, false]);
}
