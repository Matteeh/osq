//! Opencode harness tests: a fake opencode, start errors, agent names and
//! the harness built from osq.toml.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use osq_core::event::{Event, FileChangedData, TextData, TokensData, ToolData, UsageLimitData};
use osq_kernel_config::parse_config;
use osq_kernel_harnesses::{OpencodeHarness, OpencodeSettings, opencode_args};
use osq_kernel_runners::{Harness, HarnessExit, Role, StartError, StartRequest};
use serde_json::Number;

/// The prompt every start gives opencode.
const PROMPT: &str = "Do task 1.";

/// The grace every fake start gives the process runner.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// The export timeout every fake start gives opencode.
const EXPORT_TIMEOUT: Duration = Duration::from_secs(5);

/// The longest a row may take before the test calls the harness stuck.
const ROW_LIMIT: Duration = Duration::from_secs(5);

/// The timeout the timeout row gives opencode.
const ROW_TIMEOUT: Duration = Duration::from_millis(300);

/// The stall the stall row watches.
const ROW_STALL: Duration = Duration::from_secs(1);

/// The session id the captured run and export name.
const SESSION_ID: &str = "ses_d5ff54c3affepaTaHwA9dD2ftk";

/// The agent names the scenario expects, in order.
const AGENT_NAMES: &[&str] = &[
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_DIR",
    "OPENCODE_API_KEY",
    "ANTHROPIC_API_KEY",
    "OPENAI_API_KEY",
    "DEEPSEEK_API_KEY",
    "OPENROUTER_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_GENERATIVE_AI_API_KEY",
    "GROQ_API_KEY",
    "XAI_API_KEY",
    "MISTRAL_API_KEY",
];

/// What events a row expects.
#[derive(Clone, Copy)]
enum ExpectedEvents {
    /// The captured run, then the session remainder.
    CapturedThenRemainder,
    /// Only the captured run.
    Captured,
    /// One usage limit event with this error.
    UsageLimit(&'static str),
    /// No event.
    None,
}

/// One row of the "Opencode tasks with a fake opencode" table.
struct Row {
    /// The row's name for assertions.
    name: &'static str,
    /// The fake's mode.
    mode: &'static str,
    /// The task timeout, or none.
    timeout: Option<Duration>,
    /// The task stall, or none.
    stall: Option<Duration>,
    /// The expected exit code.
    exit_code: i32,
    /// Whether the start timed out.
    timed_out: bool,
    /// Whether the start stalled.
    stalled: bool,
    /// The events the start gives.
    events: ExpectedEvents,
    /// The exit's error, or none.
    error: Option<&'static str>,
    /// The least time the start may take, or none.
    least: Option<Duration>,
    /// The session id `export-args.txt` names, or none when the file is absent.
    export_session: Option<&'static str>,
}

/// The rows of the "Opencode tasks with a fake opencode" table, in order.
const ROWS: &[Row] = &[
    Row {
        name: "work",
        mode: "work",
        timeout: None,
        stall: None,
        exit_code: 0,
        timed_out: false,
        stalled: false,
        events: ExpectedEvents::CapturedThenRemainder,
        error: None,
        least: None,
        export_session: Some(SESSION_ID),
    },
    Row {
        name: "export-fails",
        mode: "export-fails",
        timeout: None,
        stall: None,
        exit_code: 0,
        timed_out: false,
        stalled: false,
        events: ExpectedEvents::Captured,
        error: None,
        least: None,
        export_session: Some(SESSION_ID),
    },
    Row {
        name: "quota",
        mode: "quota",
        timeout: None,
        stall: None,
        exit_code: 1,
        timed_out: false,
        stalled: false,
        events: ExpectedEvents::UsageLimit("Monthly quota exceeded"),
        error: Some("Monthly quota exceeded"),
        least: None,
        export_session: Some("s1"),
    },
    Row {
        name: "no-agent",
        mode: "no-agent",
        timeout: None,
        stall: None,
        exit_code: 1,
        timed_out: false,
        stalled: false,
        events: ExpectedEvents::None,
        error: Some("Agent not found: \"osq-coder\""),
        least: None,
        export_session: Some("s1"),
    },
    Row {
        name: "fail",
        mode: "fail",
        timeout: None,
        stall: None,
        exit_code: 2,
        timed_out: false,
        stalled: false,
        events: ExpectedEvents::None,
        error: Some("boom\n"),
        least: None,
        export_session: None,
    },
    Row {
        name: "hang-timeout",
        mode: "hang",
        timeout: Some(ROW_TIMEOUT),
        stall: None,
        exit_code: 124,
        timed_out: true,
        stalled: false,
        events: ExpectedEvents::None,
        error: Some("Task execution timed out"),
        least: Some(ROW_TIMEOUT),
        export_session: None,
    },
    Row {
        name: "hang-stall",
        mode: "hang",
        timeout: None,
        stall: Some(ROW_STALL),
        exit_code: 1,
        timed_out: true,
        stalled: true,
        events: ExpectedEvents::None,
        error: Some("stalled: no output for 1 seconds"),
        least: None,
        export_session: None,
    },
];

/// What one fake start produced.
struct Started {
    /// The folder the fake ran in.
    folder: PathBuf,
    /// The start's result.
    result: Result<HarnessExit, StartError>,
    /// The events the harness gave, in order.
    events: Vec<Event>,
    /// How long the start took.
    elapsed: Duration,
}

/// A counter that keeps each test's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("opencode_harness")
        .join(format!("{name}-{number}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// The committed fake opencode's absolute path.
fn fake_opencode() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/fake-opencode/run.sh")
        .to_string_lossy()
        .into_owned()
}

/// The settings the fake scenarios use.
fn settings() -> OpencodeSettings {
    OpencodeSettings {
        agent: "osq-coder".to_owned(),
        variant: Some("high".to_owned()),
    }
}

/// Builds one start request with exactly the fake's mode.
fn request(
    folder: &Path,
    mode: &str,
    model: Option<&str>,
    timeout: Option<Duration>,
    stall: Option<Duration>,
) -> StartRequest {
    let env = [("FAKE_OPENCODE_MODE".to_owned(), mode.to_owned())]
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    StartRequest {
        role: Role::Executor,
        harness: "opencode".to_owned(),
        model: model.map(str::to_owned),
        prompt: PROMPT.to_owned(),
        cwd: folder.to_path_buf(),
        env,
        timeout,
        stall,
        record: None,
        output: None,
        adopt: false,
    }
}

/// Runs one row in a fresh folder.
fn start_row(row: &Row) -> Started {
    let folder = temporary_folder(row.name);
    let mut harness = OpencodeHarness::new(fake_opencode(), settings(), KILL_GRACE, EXPORT_TIMEOUT);
    let request = request(&folder, row.mode, Some("m-role"), row.timeout, row.stall);
    let mut events = Vec::new();
    let started = Instant::now();
    let result = harness.start(&request, &mut |event| events.push(event));
    Started {
        folder,
        result,
        events,
        elapsed: started.elapsed(),
    }
}

/// Builds a `tool` event.
fn tool(tool: &str, summary: &str) -> Event {
    Event::Tool(ToolData {
        tool: tool.to_owned(),
        summary: summary.to_owned(),
    })
}

/// Builds a `file_changed` event.
fn file_changed(path: &str) -> Event {
    Event::FileChanged(FileChangedData {
        path: path.to_owned(),
    })
}

/// Builds a `text` event.
fn text(text: &str) -> Event {
    Event::Text(TextData {
        text: text.to_owned(),
    })
}

/// Builds a `tokens` event with every streamed count present.
fn tokens(prompt: u64, candidate: u64, cached: u64, reasoning: u64, cost: Option<Number>) -> Event {
    Event::Tokens(TokensData {
        prompt_tokens: prompt,
        candidate_tokens: candidate,
        total_tokens: Some(prompt + candidate),
        cached_tokens: Some(cached),
        reasoning_tokens: Some(reasoning),
        cost,
        provider: None,
        model: None,
    })
}

/// Builds a `usage_limit` event with no reset time.
fn usage_limit(error: Option<&str>) -> Event {
    Event::UsageLimit(UsageLimitData {
        resets_at: None,
        error: error.map(str::to_owned),
    })
}

/// Turns a JSON number text into the number as written.
fn number(text: &str) -> Number {
    serde_json::from_str::<Number>(text).expect("a JSON number")
}

/// The events the "Captured opencode run" scenario gives, in order.
fn captured_events() -> Vec<Event> {
    vec![
        tool("read", "a.txt"),
        tokens(9414, 38, 256, 1, Some(number("0.001436268"))),
        tool("write", "b.txt"),
        file_changed("b.txt"),
        tokens(262, 54, 9472, 1, Some(number("0.00010071599999999999"))),
        tool("edit", "b.txt"),
        file_changed("b.txt"),
        tokens(334, 72, 9472, 1, Some(number("0.000122316"))),
        tool("shell", "ls"),
        tokens(168, 37, 9728, 1, Some(number("0.000077184"))),
        text("Done. `b.txt` now contains \"bye\"."),
    ]
}

/// Checks the remainder tokens event against the captured session scenario.
fn assert_remainder(event: &Event, row: &str) {
    let Event::Tokens(data) = event else {
        panic!("row {row} expected a remainder tokens event, got {event:?}");
    };
    assert_eq!(data.prompt_tokens, 781, "row {row} remainder prompt");
    assert_eq!(data.candidate_tokens, 25, "row {row} remainder candidate");
    assert_eq!(data.total_tokens, Some(806), "row {row} remainder total");
    assert_eq!(data.cached_tokens, Some(9728), "row {row} remainder cached");
    assert_eq!(
        data.reasoning_tokens,
        Some(1),
        "row {row} remainder reasoning"
    );
    assert_eq!(data.provider, None, "row {row} remainder provider");
    assert_eq!(data.model, None, "row {row} remainder model");
    let cost = data
        .cost
        .as_ref()
        .and_then(Number::as_f64)
        .expect("the remainder carries a cost");
    assert!(
        (cost - 0.000_133_084).abs() < 0.000_000_000_001,
        "row {row} remainder cost {cost} is within 1e-12 of 0.000133084"
    );
}

/// Checks one row's events against its expected kind.
fn assert_events(row: &Row, actual: &[Event]) {
    match row.events {
        ExpectedEvents::Captured => {
            assert_eq!(
                captured_events().as_slice(),
                actual,
                "row {} events",
                row.name
            );
        }
        ExpectedEvents::CapturedThenRemainder => {
            let expected = captured_events();
            assert_eq!(
                actual.len(),
                expected.len() + 1,
                "row {} captured plus remainder count",
                row.name
            );
            assert_eq!(
                expected.as_slice(),
                &actual[..expected.len()],
                "row {} captured events",
                row.name
            );
            assert_remainder(&actual[expected.len()], row.name);
        }
        ExpectedEvents::UsageLimit(error) => {
            assert_eq!(
                vec![usage_limit(Some(error))].as_slice(),
                actual,
                "row {} usage limit event",
                row.name
            );
        }
        ExpectedEvents::None => {
            assert!(
                actual.is_empty(),
                "row {} has no event: {actual:?}",
                row.name
            );
        }
    }
}

/// Reads a fake's written arguments, or none when the file is missing.
fn written_lines(path: &Path) -> Option<Vec<String>> {
    fs::read_to_string(path)
        .ok()
        .map(|text| text.lines().map(str::to_owned).collect())
}

/// Checks one row's exit, events, arguments and timing.
fn assert_row(row: &Row) {
    let started = start_row(row);
    let exit = match started.result {
        Ok(exit) => exit,
        Err(error) => panic!("row {} failed with {}", row.name, error.message),
    };
    assert_eq!(row.exit_code, exit.exit_code, "row {} exit code", row.name);
    assert_eq!(row.timed_out, exit.timed_out, "row {} timed out", row.name);
    assert_eq!(row.stalled, exit.stalled, "row {} stalled", row.name);
    assert_eq!(
        row.error.map(str::to_owned),
        exit.error,
        "row {} error",
        row.name
    );
    assert_events(row, &started.events);
    assert!(
        started.elapsed < ROW_LIMIT,
        "row {} took {:?}",
        row.name,
        started.elapsed
    );
    if let Some(least) = row.least {
        assert!(
            started.elapsed >= least,
            "row {} returned in {:?}, before {least:?}",
            row.name,
            started.elapsed
        );
    }
    assert_eq!(
        opencode_args(&settings(), Some("m-role"), PROMPT),
        written_lines(&started.folder.join("args.txt")).expect("the fake wrote args.txt"),
        "row {} arguments",
        row.name
    );
    check_export_args(row, &started.folder);
}

/// Checks the export call's written arguments, or that it never ran.
fn check_export_args(row: &Row, folder: &Path) {
    let path = folder.join("export-args.txt");
    match row.export_session {
        Some(session) => {
            let expected = [
                "session".to_owned(),
                "export".to_owned(),
                "--standalone".to_owned(),
                session.to_owned(),
            ];
            assert_eq!(
                expected.as_slice(),
                written_lines(&path)
                    .expect("the session call wrote export-args.txt")
                    .as_slice(),
                "row {} export arguments",
                row.name
            );
        }
        None => assert!(!path.exists(), "row {} starts no session export", row.name),
    }
}

/// Covers: rust-harnesses/opencode-tasks-with-a-fake-opencode
#[test]
fn opencode_tasks_with_a_fake_opencode() {
    for row in ROWS {
        assert_row(row);
    }
}

/// Covers: rust-harnesses/opencode-harness-that-cannot-start
#[test]
fn opencode_harness_that_cannot_start() {
    let folder = temporary_folder("cannot-start");
    let mut harness = OpencodeHarness::new(
        "/nonexistent/opencode".to_owned(),
        settings(),
        KILL_GRACE,
        EXPORT_TIMEOUT,
    );
    let mut events = Vec::new();
    let error = harness
        .start(
            &request(&folder, "work", Some("m-role"), None, None),
            &mut |event| events.push(event),
        )
        .expect_err("a missing program cannot start");
    assert!(
        error
            .message
            .starts_with("cannot start /nonexistent/opencode: "),
        "the start error is {}",
        error.message
    );
    assert!(events.is_empty(), "on_event received {events:?}");
}

/// Covers: rust-harnesses/opencode-agent-names
#[test]
fn opencode_agent_names() {
    let harness = OpencodeHarness::new(
        "opencode".to_owned(),
        settings(),
        KILL_GRACE,
        EXPORT_TIMEOUT,
    );
    let expected: Vec<String> = AGENT_NAMES.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(expected, harness.agent_env(), "the opencode agent names");
    assert_eq!(None, harness.harness_version(), "opencode has no version");
}

/// One row of the "Opencode harness built from osq.toml" table.
struct ConfigRow {
    /// The osq.toml text.
    text: &'static str,
    /// The `OPENCODE_PATH` value, or none when unset.
    env_path: Option<&'static str>,
    /// The expected program.
    program: &'static str,
    /// The expected agent.
    agent: &'static str,
    /// The expected variant, or none.
    variant: Option<&'static str>,
    /// The expected kill grace.
    kill_grace: Duration,
    /// The expected export timeout.
    export_timeout: Duration,
}

/// The rows of the "Opencode harness built from osq.toml" table.
const CONFIG_ROWS: &[ConfigRow] = &[
    ConfigRow {
        text: "",
        env_path: None,
        program: "opencode",
        agent: "osq-coder",
        variant: None,
        kill_grace: Duration::from_millis(5000),
        export_timeout: Duration::from_secs(10),
    },
    ConfigRow {
        text: "[opencode]\nbin = \"/opt/opencode\"\nagent = \"mine\"\nvariant = \"high\"",
        env_path: None,
        program: "/opt/opencode",
        agent: "mine",
        variant: Some("high"),
        kill_grace: Duration::from_millis(5000),
        export_timeout: Duration::from_secs(10),
    },
    ConfigRow {
        text: "[opencode]\nbin = \"/opt/opencode\"\n[timeouts]\nharnessKillGracePeriodMs = 300\nharnessPreflightSeconds = 3",
        env_path: Some("/env/opencode"),
        program: "/env/opencode",
        agent: "osq-coder",
        variant: None,
        kill_grace: Duration::from_millis(300),
        export_timeout: Duration::from_secs(3),
    },
];

/// Covers: rust-harnesses/opencode-harness-built-from-osq-toml
#[test]
fn opencode_harness_built_from_osq_toml() {
    for (index, row) in CONFIG_ROWS.iter().enumerate() {
        let config = parse_config(row.text).expect("the row's osq.toml parses");
        let mut env = BTreeMap::new();
        if let Some(path) = row.env_path {
            env.insert("OPENCODE_PATH".to_owned(), path.to_owned());
        }
        let actual = OpencodeHarness::from_config(&config, &env);
        let expected = OpencodeHarness::new(
            row.program.to_owned(),
            OpencodeSettings {
                agent: row.agent.to_owned(),
                variant: row.variant.map(str::to_owned),
            },
            row.kill_grace,
            row.export_timeout,
        );
        assert_eq!(expected, actual, "from-config row {}", index + 1);
    }
}
