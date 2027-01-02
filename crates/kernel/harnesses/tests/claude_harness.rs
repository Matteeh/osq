//! Claude Code harness tests: a fake claude, start errors, agent names, the
//! harness built from osq.toml and the harness picked by name.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use osq_core::event::{Event, UsageLimitData};
use osq_kernel_config::{Harness as Name, parse_config};
use osq_kernel_harnesses::{
    ClaudeHarness, ClaudeStreamState, claude_args, claude_line_events, named_harness,
};
use osq_kernel_runners::{Harness, HarnessExit, Role, StartError, StartRequest};

/// The prompt every start gives.
const PROMPT: &str = "Do task 1.";

/// The grace every fake start gives the process runner.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// The longest a row may take before the test calls the harness stuck.
const ROW_LIMIT: Duration = Duration::from_secs(5);

/// The captured run the fake prints in the mode `work`.
const RUN: &str = include_str!("fixtures/claude/claude-run.jsonl");

/// Creates a fresh temporary folder under the crate's target folder.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("claude_harness")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// The harness that starts the committed fake claude.
fn fake(sandbox: bool) -> ClaudeHarness {
    let bin = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-claude/run.sh");
    ClaudeHarness::new(bin.to_string_lossy().into_owned(), sandbox, KILL_GRACE)
}

/// Builds one start request in `cwd` with the fake's mode.
fn request(cwd: &Path, mode: &str) -> StartRequest {
    StartRequest {
        role: Role::Planner,
        harness: "claude".to_owned(),
        model: Some("m-role".to_owned()),
        prompt: PROMPT.to_owned(),
        cwd: cwd.to_path_buf(),
        env: BTreeMap::from([("FAKE_CLAUDE_MODE".to_owned(), mode.to_owned())]),
        timeout: None,
        stall: None,
        record: None,
        output: None,
        adopt: false,
    }
}

/// Starts `request`, giving the exit and every event.
fn start(
    harness: &mut ClaudeHarness,
    request: &StartRequest,
) -> (Result<HarnessExit, StartError>, Vec<Event>) {
    let mut events = Vec::new();
    let result = harness.start(request, &mut |event| events.push(event));
    (result, events)
}

/// The text the fake writes for these arguments.
fn lines(args: &[String]) -> String {
    format!("{}\n", args.join("\n"))
}

/// The events of the captured run.
fn captured() -> Vec<Event> {
    let mut state = ClaudeStreamState::default();
    RUN.lines()
        .flat_map(|line| claude_line_events(line, "/", &mut state))
        .collect()
}

/// Builds an exit with a code, whether it timed out and stalled, and an error.
fn exit(code: i32, timed_out: bool, stalled: bool, error: Option<&str>) -> HarnessExit {
    HarnessExit {
        exit_code: code,
        timed_out,
        stalled,
        error: error.map(str::to_owned),
    }
}

/// Covers: rust-harnesses/runs-with-a-fake-claude-code
#[test]
fn runs_with_a_fake_claude_code() {
    let limit = Event::UsageLimit(UsageLimitData {
        resets_at: Some("2027-01-02T19:00:00.000Z".to_owned()),
        error: None,
    });
    let short = Some(Duration::from_millis(300));
    let second = Some(Duration::from_secs(1));
    let rows = [
        (
            "work",
            None,
            None,
            captured().len(),
            exit(0, false, false, None),
        ),
        (
            "limit",
            None,
            None,
            1,
            exit(1, false, false, Some("You have hit your limit")),
        ),
        (
            "login",
            None,
            None,
            0,
            exit(1, false, false, Some("Not logged in")),
        ),
        ("fail", None, None, 0, exit(2, false, false, Some("boom"))),
        ("quiet", None, None, 0, exit(3, false, false, None)),
        (
            "hang",
            short,
            None,
            0,
            exit(124, true, false, Some("Task execution timed out")),
        ),
        (
            "hang",
            None,
            second,
            0,
            exit(1, true, true, Some("stalled: no output for 1 seconds")),
        ),
    ];
    for (index, (mode, timeout, stall, count, expected)) in rows.into_iter().enumerate() {
        let cwd = folder(&format!("row-{index}"));
        let mut request = request(&cwd, mode);
        request.timeout = timeout;
        request.stall = stall;
        let began = Instant::now();
        let (result, events) = start(&mut fake(false), &request);
        assert!(
            began.elapsed() < ROW_LIMIT,
            "row {index} {mode} ends in time"
        );
        assert_eq!(
            result.expect("the fake starts"),
            expected,
            "row {index} {mode}"
        );
        assert_eq!(events.len(), count, "row {index} {mode}: {events:?}");
        if mode == "limit" {
            assert_eq!(events, std::slice::from_ref(&limit));
        }
        assert_eq!(
            fs::read_to_string(cwd.join("args.txt")).expect("the fake wrote its arguments"),
            lines(&claude_args(false, false, Some("m-role"), PROMPT)),
            "row {index} {mode}"
        );
    }
}

/// Covers: rust-harnesses/an-api-key-needs-no-login
#[test]
fn an_api_key_needs_no_login() {
    for (key, sandbox, bare) in [("sk-1", true, true), ("  ", true, false)] {
        let cwd = folder(&format!("key-{bare}"));
        let mut request = request(&cwd, "quiet");
        request
            .env
            .insert("ANTHROPIC_API_KEY".to_owned(), key.to_owned());
        let _ = start(&mut fake(sandbox), &request);
        assert_eq!(
            fs::read_to_string(cwd.join("args.txt")).expect("the fake wrote its arguments"),
            lines(&claude_args(sandbox, bare, Some("m-role"), PROMPT)),
            "key {key:?}"
        );
    }
}

/// Covers: rust-harnesses/claude-code-writes-to-files
#[test]
fn claude_code_writes_to_files() {
    let cwd = folder("files");
    let (piped, piped_events) = start(&mut fake(false), &request(&cwd, "work"));
    let mut detached = request(&cwd, "work");
    detached.output = Some(cwd.join("out/1"));
    fs::create_dir_all(cwd.join("out")).expect("the output folder is created");
    let (filed, filed_events) = start(&mut fake(false), &detached);
    assert_eq!(filed.expect("it starts"), piped.expect("it starts"));
    assert_eq!(filed_events, piped_events);
    assert_eq!(
        fs::read_to_string(cwd.join("out/1.jsonl")).expect("the output is kept"),
        RUN
    );
}

/// Covers: rust-harnesses/claude-code-that-cannot-start
#[test]
fn claude_code_that_cannot_start() {
    let cwd = folder("cannot-start");
    let mut missing = ClaudeHarness::new("/nonexistent/claude".to_owned(), false, KILL_GRACE);
    let (result, events) = start(&mut missing, &request(&cwd, "work"));
    let message = result.expect_err("no program").message;
    assert!(
        message.starts_with("cannot start /nonexistent/claude: "),
        "{message}"
    );
    assert_eq!(events, []);
    let mut adopt = request(&cwd, "work");
    adopt.adopt = true;
    let (result, _) = start(&mut fake(false), &adopt);
    assert_eq!(
        result.expect_err("nothing to adopt").message,
        "cannot adopt without output files and a process record"
    );
}

/// Covers: rust-harnesses/claude-code-built-from-osq-toml
#[test]
fn claude_code_built_from_osq_toml() {
    let rows = [
        ("", "claude", false, 5000),
        (
            "[claude]\nbin = \"/opt/claude\"\nsandbox = true\n[timeouts]\nharnessKillGracePeriodMs = 300\n",
            "/opt/claude",
            true,
            300,
        ),
    ];
    for (text, bin, sandbox, grace) in rows {
        let config = parse_config(text).expect("the config parses");
        let harness = ClaudeHarness::from_config(&config);
        assert_eq!(
            harness,
            ClaudeHarness::new(bin.to_owned(), sandbox, Duration::from_millis(grace)),
            "{text}"
        );
        assert_eq!(harness.harness_version(), None);
        assert_eq!(
            harness.agent_env(),
            [
                "ANTHROPIC_API_KEY",
                "ANTHROPIC_AUTH_TOKEN",
                "ANTHROPIC_BASE_URL",
                "CLAUDE_CODE_OAUTH_TOKEN",
                "CLAUDE_CONFIG_DIR"
            ]
        );
    }
}

/// Covers: rust-harnesses/harness-by-name
#[test]
fn harness_by_name() {
    let config = parse_config("").expect("the config parses");
    let first = |name| {
        named_harness(name, &config, &BTreeMap::new()).map(|harness| harness.agent_env()[0].clone())
    };
    assert_eq!(first(Name::Claude).as_deref(), Some("ANTHROPIC_API_KEY"));
    assert_eq!(first(Name::Opencode).as_deref(), Some("OPENCODE_CONFIG"));
    for name in [
        Name::Pi,
        Name::Opencode,
        Name::Claude,
        Name::Agy,
        Name::Codex,
        Name::Mock,
    ] {
        assert_eq!(first(name).is_some(), name.is_startable(), "{name:?}");
    }
}
