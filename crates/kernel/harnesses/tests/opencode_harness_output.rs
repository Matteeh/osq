//! Opencode output-file tests: a detached opencode writes files, and adoption
//! reads them.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use osq_core::event::{Event, FileChangedData, TextData, TokensData, ToolData};
use osq_kernel_config::Config;
use osq_kernel_harnesses::{OpencodeHarness, OpencodeSettings};
use osq_kernel_runners::{Harness, HarnessExit, Role, StartError, StartRequest};
use serde_json::Number;

/// The prompt every start gives opencode.
const PROMPT: &str = "Do task 1.";

/// The grace every fake start gives the process runner.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// The export timeout every fake start gives opencode.
const EXPORT_TIMEOUT: Duration = Duration::from_secs(5);

/// The poll a harness built from config reads under test.
const CONFIGURED_POLL: Duration = Duration::from_millis(1234);

/// The captured opencode run stream, committed beside this test.
const RUN_STREAM: &str = include_str!("fixtures/opencode/opencode-run.jsonl");

/// The stdout line the fake's `no-agent` mode writes.
const NO_AGENT_STDOUT: &str = "{\"type\":\"error\",\"sessionID\":\"s1\",\"error\":{\"type\":\"unknown\",\"message\":\"Agent not found: \\\"osq-coder\\\"\"}}\n";

/// One row of the "Opencode writes to files" table.
struct Row {
    /// The row's fake mode.
    mode: &'static str,
    /// Everything the fake writes to stdout.
    stdout: &'static str,
}

/// The rows of the "Opencode writes to files" table, in table order.
const ROWS: &[Row] = &[
    Row {
        mode: "work",
        stdout: RUN_STREAM,
    },
    Row {
        mode: "no-agent",
        stdout: NO_AGENT_STDOUT,
    },
    Row {
        mode: "fail",
        stdout: "",
    },
];

/// One row of the "Opencode adoption needs files and a record" table.
struct AdoptionRow {
    /// The row's `output`, present when the row names one.
    output: bool,
    /// The row's `record`, present when the row names one.
    record: bool,
}

/// The rows of the "Opencode adoption needs files and a record" table, in order.
const ADOPTION_ROWS: &[AdoptionRow] = &[
    AdoptionRow {
        output: false,
        record: true,
    },
    AdoptionRow {
        output: true,
        record: false,
    },
];

/// A counter that keeps each test's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("opencode_harness_output")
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

/// The settings every fake start uses.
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
    output: Option<PathBuf>,
    record: Option<PathBuf>,
    adopt: bool,
) -> StartRequest {
    let env = [("FAKE_OPENCODE_MODE".to_owned(), mode.to_owned())]
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    StartRequest {
        role: Role::Executor,
        harness: "opencode".to_owned(),
        model: Some("m-role".to_owned()),
        prompt: PROMPT.to_owned(),
        cwd: folder.to_path_buf(),
        env,
        timeout: None,
        stall: None,
        record,
        output,
        adopt,
    }
}

/// Runs one start and gives its events and result.
fn start(
    harness: &mut OpencodeHarness,
    request: &StartRequest,
) -> (Vec<Event>, Result<HarnessExit, StartError>) {
    let mut events = Vec::new();
    let result = harness.start(request, &mut |event| events.push(event));
    (events, result)
}

/// Gives the stdout file `ProcessFiles::at` builds from one stem.
fn stdout_path(stem: &Path) -> PathBuf {
    let mut text = stem.as_os_str().to_os_string();
    text.push(".jsonl");
    PathBuf::from(text)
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

/// Checks the events of "Captured opencode run" then the remainder.
fn assert_captured_then_remainder(actual: &[Event]) {
    let expected = captured_events();
    assert_eq!(
        actual.len(),
        expected.len() + 1,
        "captured plus remainder count"
    );
    assert_eq!(
        expected.as_slice(),
        &actual[..expected.len()],
        "captured events"
    );
    let Event::Tokens(data) = &actual[expected.len()] else {
        panic!(
            "expected a remainder tokens event, got {:?}",
            actual[expected.len()]
        );
    };
    assert_eq!(data.prompt_tokens, 781, "remainder prompt");
    assert_eq!(data.candidate_tokens, 25, "remainder candidate");
    assert_eq!(data.total_tokens, Some(806), "remainder total");
    assert_eq!(data.cached_tokens, Some(9728), "remainder cached");
    assert_eq!(data.reasoning_tokens, Some(1), "remainder reasoning");
    let cost = data
        .cost
        .as_ref()
        .and_then(Number::as_f64)
        .expect("the remainder carries a cost");
    assert!(
        (cost - 0.000_133_084).abs() < 0.000_000_000_001,
        "remainder cost {cost} is within 1e-12 of 0.000133084"
    );
}

/// Covers: rust-harnesses/opencode-writes-to-files
#[test]
fn opencode_writes_to_files() {
    for row in ROWS {
        let piped_folder = temporary_folder(&format!("{}-piped", row.mode));
        let mut piped =
            OpencodeHarness::new(fake_opencode(), settings(), KILL_GRACE, EXPORT_TIMEOUT);
        let (piped_events, piped_result) = start(
            &mut piped,
            &request(&piped_folder, row.mode, None, None, false),
        );

        let output_folder = temporary_folder(&format!("{}-output", row.mode));
        let output = output_folder.join("out").join("1");
        let mut detached =
            OpencodeHarness::new(fake_opencode(), settings(), KILL_GRACE, EXPORT_TIMEOUT);
        let (detached_events, detached_result) = start(
            &mut detached,
            &request(&output_folder, row.mode, Some(output.clone()), None, false),
        );

        assert_eq!(piped_events, detached_events, "row {} events", row.mode);
        assert_eq!(piped_result, detached_result, "row {} exit", row.mode);
        assert_eq!(
            row.stdout,
            fs::read_to_string(stdout_path(&output)).expect("the output file is readable"),
            "row {} output file",
            row.mode
        );
    }
}

/// Covers: rust-harnesses/opencode-harness-built-from-osq-toml
#[test]
fn harnesses_hold_their_output_poll() {
    let mut config = Config::default();
    config.timeouts.output_poll = CONFIGURED_POLL;
    config.opencode.bin = Some("/custom/opencode".to_owned());
    let configured = OpencodeHarness::from_config(&config, &BTreeMap::new());
    assert!(
        format!("{configured:?}").contains("output_poll: 1.234s"),
        "the configured harness polls with {CONFIGURED_POLL:?}: {configured:?}"
    );

    let fresh = OpencodeHarness::new(
        "opencode".to_owned(),
        settings(),
        KILL_GRACE,
        EXPORT_TIMEOUT,
    );
    assert!(
        format!("{fresh:?}").contains("output_poll: 200ms"),
        "the new harness polls with the default: {fresh:?}"
    );
}

/// Runs one shell that exits at once and gives its now-ended process id.
fn exited_pid() -> u32 {
    let mut child = std::process::Command::new("/bin/sh")
        .args(["-c", "exit 0"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("the shell starts");
    let pid = child.id();
    child.wait().expect("the shell exits");
    pid
}

/// Covers: rust-harnesses/adopted-opencode-reads-the-files
#[test]
fn adopted_opencode_reads_the_files() {
    let folder = temporary_folder("adopted");
    let output = folder.join("out").join("1");
    fs::create_dir_all(output.parent().expect("the output has a parent folder"))
        .expect("the output folder is created");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/opencode/opencode-run.jsonl");
    let stdout = stdout_path(&output);
    fs::copy(&fixture, &stdout).expect("the captured stream is copied");
    fs::write(output.with_extension("exit"), "0\n").expect("the exit file is written");
    let record = folder.join("running").join("1.process.json");
    fs::create_dir_all(record.parent().expect("the record has a parent folder"))
        .expect("the running folder is created");
    let pid = exited_pid();
    fs::write(
        &record,
        format!("{{\"pid\":{pid},\"pgid\":{pid},\"startTicks\":null}}\n"),
    )
    .expect("the process record is written");

    let mut harness = OpencodeHarness::new(fake_opencode(), settings(), KILL_GRACE, EXPORT_TIMEOUT);
    let (events, result) = start(
        &mut harness,
        &request(
            &folder,
            "work",
            Some(output.clone()),
            Some(record.clone()),
            true,
        ),
    );
    assert_captured_then_remainder(&events);
    assert_eq!(
        Ok(HarnessExit {
            exit_code: 0,
            timed_out: false,
            stalled: false,
            error: None,
        }),
        result
    );
    assert!(
        !folder.join("args.txt").exists(),
        "an adopted start runs no new opencode task"
    );
    assert!(!record.exists(), "the adopted record is removed");
}

/// Covers: rust-harnesses/opencode-adoption-needs-files-and-a-record
#[test]
fn adoption_needs_files_and_a_record() {
    for (index, row) in ADOPTION_ROWS.iter().enumerate() {
        let folder = temporary_folder("adoption-error");
        let output = row.output.then(|| folder.join("out").join("1"));
        let record = row
            .record
            .then(|| folder.join("running").join("1.process.json"));
        let mut harness =
            OpencodeHarness::new(fake_opencode(), settings(), KILL_GRACE, EXPORT_TIMEOUT);
        let (events, result) = start(
            &mut harness,
            &request(&folder, "work", output, record, true),
        );
        let error = result.expect_err("an adopted start without files and a record fails");
        assert_eq!(
            "cannot adopt without output files and a process record",
            error.message,
            "adoption row {}",
            index + 1
        );
        assert!(
            events.is_empty(),
            "adoption row {} gives no event",
            index + 1
        );
    }
}
