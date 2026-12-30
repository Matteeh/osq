//! Proves the MCP server's session, protocol versions, silent client, command
//! data, refusals and configured-server refusal through a child process.

mod toolbox;

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use osq_core::{Access, CommandGroup, Feature, FeatureError, Invocation, Output};
use osq_server::McpFeature;
use serde_json::{Map, Value, json};

/// The env var that makes `mcp_worker` run the command as a child.
const WORKER_ROOT: &str = "OSQ_MCP_WORKER_ROOT";

/// The env var that makes `mcp_worker` expect a failed feature run.
const WORKER_FAILURE: &str = "OSQ_MCP_WORKER_FAILURE";

/// How long the worker waits before ending itself.
const WORKER_LIFETIME: Duration = Duration::from_secs(20);

/// How long a test waits for the worker to end before failing.
const WAIT: Duration = Duration::from_secs(10);

/// How long the exit wait sleeps between checks.
const POLL: Duration = Duration::from_millis(20);

/// The instructions the handshake must report.
const INSTRUCTIONS: &str = "Run the plan tool for the change you were asked to plan, read the plan-prompt.md it names and follow it, write only inside that change folder, and run lint until it passes. Leave approval to a human.";

/// The failure text when `OSQ_SERVER` is configured.
const CONFIGURED_SERVER: &str =
    "OSQ_SERVER is set, and osq mcp cannot reach a server yet; unset it, or run osq-ts mcp";

/// Creates an empty scratch root named `box` for one test.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mcp")
        .join(name)
        .join("box");
    let parent = root.parent().expect("the scratch root has a parent");
    let _ = fs::remove_dir_all(parent);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Creates a scratch project with an `openspec` folder.
fn project(name: &str) -> PathBuf {
    let root = scratch(name);
    fs::create_dir_all(root.join("openspec")).expect("the openspec folder is created");
    root
}

/// Builds one `tools/call` line with an id.
fn call_line(id: u64, name: &str, arguments: &Value) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments },
    })
    .to_string()
}

/// Builds one `initialize` line for a protocol version.
fn initialize_line(id: u64, version: &str) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "initialize",
        "params": {
            "protocolVersion": version,
            "capabilities": {},
            "clientInfo": { "name": "test", "version": "0" },
        },
    })
    .to_string()
}

/// Builds the `_meta` a modern request carries for a version.
fn modern_meta(version: &str) -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": version,
        "io.modelcontextprotocol/clientCapabilities": {},
    })
}

/// Builds the expected tool entry a tool list holds.
fn expected_tool(
    name: &str,
    description: &str,
    inputs: &[(&str, &str, bool)],
    read_only: bool,
) -> Value {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for (input, about, needed) in inputs {
        properties.insert(
            (*input).to_owned(),
            json!({ "type": "string", "description": about }),
        );
        if *needed {
            required.push(Value::String((*input).to_owned()));
        }
    }
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": false,
        },
        "annotations": { "readOnlyHint": read_only },
    })
}

/// The four tools the toolbox feature offers, in registry order.
fn expected_tools() -> Vec<Value> {
    vec![
        expected_tool(
            "say",
            "Print one word",
            &[("word", "the word to say", true)],
            true,
        ),
        expected_tool(
            "make",
            "Make one line",
            &[
                ("a", "the first word", true),
                ("b", "the second word", false),
                ("c", "the third word", false),
            ],
            false,
        ),
        expected_tool(
            "look",
            "Look at one word",
            &[("word", "the word to look at", true)],
            true,
        ),
        expected_tool(
            "put",
            "Put one word",
            &[("word", "the word to put", true)],
            false,
        ),
    ]
}

/// The answer with the given id, or panics.
fn answer_for(answers: &[Value], id: u64) -> &Value {
    answers
        .iter()
        .find(|answer| answer["id"] == json!(id))
        .unwrap_or_else(|| panic!("no answer for id {id}"))
}

/// The text and isError of one `tools/call` answer.
fn tool_text(answer: &Value) -> (&str, bool) {
    let result = &answer["result"];
    let text = result["content"][0]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("answer has no text: {answer}"));
    let failed = result["isError"]
        .as_bool()
        .unwrap_or_else(|| panic!("answer has no isError: {answer}"));
    (text, failed)
}

/// The JSON values answered on stdout, from the first `{"jsonrpc"` on.
fn parse_answers(lines: &[String]) -> Vec<Value> {
    lines
        .iter()
        .filter_map(|line| {
            let start = line.find("{\"jsonrpc\"")?;
            let mut values =
                serde_json::Deserializer::from_str(&line[start..]).into_iter::<Value>();
            match values.next() {
                Some(Ok(value)) => Some(value),
                Some(Err(error)) => panic!("bad answer in {line:?}: {error}"),
                None => None,
            }
        })
        .collect()
}

/// The child worker and the thread reading its stdout lines.
struct Worker {
    /// The running child process.
    child: Child,
    /// The thread that collects the child's stdout.
    reader: JoinHandle<Vec<String>>,
}

/// Starts this test binary again as the mcp worker and writes all its input.
fn spawn_worker(root: &Path, server: &str, failure: Option<&str>, lines: &[String]) -> Worker {
    let program = std::env::current_exe().expect("the test binary names itself");
    let mut command = Command::new(program);
    command
        .args(["--exact", "mcp_worker", "--nocapture"])
        .env(WORKER_ROOT, root)
        .env("OSQ_SERVER", server)
        .env_remove(WORKER_FAILURE)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    if let Some(text) = failure {
        command.env(WORKER_FAILURE, text);
    }
    let mut child = command.spawn().expect("the worker starts");
    let mut stdin = child.stdin.take().expect("the worker has piped input");
    for line in lines {
        writeln!(stdin, "{line}").expect("the line is written");
    }
    drop(stdin);
    let stdout = child.stdout.take().expect("the worker has piped output");
    let reader = thread::spawn(move || {
        BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
            .collect()
    });
    Worker { child, reader }
}

/// Waits for a child to exit, killing it if it does not end in time.
fn wait_for_exit(child: &mut Child) -> ExitStatus {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(status) = child.try_wait().expect("the child can be checked") {
            return status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            panic!("the worker did not end in time");
        }
        thread::sleep(POLL);
    }
}

/// Waits for the worker, then collects its status and stdout lines.
fn finish(mut worker: Worker) -> (ExitStatus, Vec<String>) {
    let status = wait_for_exit(&mut worker.child);
    let lines = worker.reader.join().expect("the output reader ends");
    (status, lines)
}

/// Runs the mcp command in this test process when the env var names a root.
///
/// Covers: rust-server/a-session-with-a-handshake
/// Covers: rust-server/protocol-versions
/// Covers: rust-server/a-client-that-says-nothing
/// Covers: rust-server/a-configured-server
#[test]
fn mcp_worker() {
    let Some(root) = std::env::var_os(WORKER_ROOT) else {
        return;
    };
    let _ = thread::spawn(|| {
        thread::sleep(WORKER_LIFETIME);
        std::process::exit(2);
    });
    let root = PathBuf::from(root);
    let feature = McpFeature::new(toolbox::registry);
    let result = feature.run(&Invocation::new(&root, "mcp", Vec::new()));
    if let Some(expected) = std::env::var_os(WORKER_FAILURE) {
        let expected = expected.to_string_lossy().into_owned();
        assert_eq!(result, Err(FeatureError::failed("mcp", expected)));
        return;
    }
    assert_eq!(result, Ok(Output::text("")));
}

/// Proves one handshake session lists and calls the tools in arrival order.
///
/// Covers: rust-server/a-session-with-a-handshake
#[test]
fn a_session_with_a_handshake() {
    let root = project("session");
    let lines = vec![
        initialize_line(1, "2025-11-25"),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string(),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }).to_string(),
        call_line(3, "say", &json!({ "word": "naps" })),
        call_line(4, "say", &json!({ "word": "panics" })),
        call_line(5, "say", &json!({ "word": "red" })),
        call_line(6, "approve", &json!({})),
        "not json".to_owned(),
        json!({ "jsonrpc": "2.0", "id": 7, "method": "ping" }).to_string(),
        call_line(8, "say", &json!({})),
    ];
    let (status, output) = finish(spawn_worker(&root, "", None, &lines));
    assert!(status.success(), "the worker ended with {status:?}");
    let answers = parse_answers(&output);
    assert_eq!(answers.len(), 8, "one answer for each request");

    let initialize = &answer_for(&answers, 1)["result"];
    assert_eq!(initialize["protocolVersion"], "2025-11-25");
    assert_eq!(initialize["capabilities"], json!({ "tools": {} }));
    assert_eq!(
        initialize["serverInfo"],
        json!({ "name": "osq", "version": env!("CARGO_PKG_VERSION") })
    );
    assert_eq!(initialize["instructions"], INSTRUCTIONS);

    let listed = answer_for(&answers, 2)["result"]["tools"]
        .as_array()
        .expect("tools/list gives a list");
    assert_eq!(listed, &expected_tools());

    let (text, failed) = tool_text(answer_for(&answers, 3));
    assert_eq!(text, "say naps\n");
    assert!(!failed);
    let (text, failed) = tool_text(answer_for(&answers, 4));
    assert_eq!(text, "the call stopped\n");
    assert!(failed);
    let (text, failed) = tool_text(answer_for(&answers, 5));
    assert_eq!(text, "say red\na warning\n");
    assert!(failed);
    let unknown = answer_for(&answers, 6);
    assert_eq!(unknown["error"]["code"], -32602);
    assert_eq!(unknown["error"]["message"], "Unknown tool: approve");
    assert_eq!(answer_for(&answers, 7)["result"], json!({}));
    let (text, failed) = tool_text(answer_for(&answers, 8));
    assert_eq!(text, "word must be a string\n");
    assert!(failed);

    let call_order: Vec<i64> = answers
        .iter()
        .filter_map(|answer| answer["id"].as_i64())
        .filter(|id| matches!(id, 3 | 4 | 5 | 6 | 8))
        .collect();
    assert_eq!(call_order, vec![3, 4, 5, 6, 8]);
}

/// Proves every row of the protocol version table.
///
/// Covers: rust-server/protocol-versions
#[test]
fn protocol_versions() {
    let root = project("versions");
    for (client, server) in [
        ("2024-11-05", "2024-11-05"),
        ("2025-03-26", "2025-03-26"),
        ("2025-06-18", "2025-06-18"),
        ("1999-01-01", "2025-11-25"),
    ] {
        let lines = vec![initialize_line(1, client)];
        let (status, output) = finish(spawn_worker(&root, "", None, &lines));
        assert!(
            status.success(),
            "initialize {client} ended with {status:?}"
        );
        let answers = parse_answers(&output);
        assert_eq!(
            answer_for(&answers, 1)["result"]["protocolVersion"],
            server,
            "initialize {client}"
        );
    }

    let discover = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "server/discover",
        "params": { "_meta": modern_meta("2026-07-28") },
    })
    .to_string();
    let (status, output) = finish(spawn_worker(&root, "", None, &[discover]));
    assert!(status.success(), "discover ended with {status:?}");
    let answers = parse_answers(&output);
    let versions = answer_for(&answers, 1)["result"]["supportedVersions"]
        .as_array()
        .expect("discover gives supported versions");
    assert!(
        versions.contains(&json!("2026-07-28")),
        "versions were {versions:?}"
    );

    let call = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": "say",
            "arguments": { "word": "hi" },
            "_meta": modern_meta("2026-07-28"),
        },
    })
    .to_string();
    let (status, output) = finish(spawn_worker(&root, "", None, &[call]));
    assert!(status.success(), "modern call ended with {status:?}");
    let answers = parse_answers(&output);
    let result = &answer_for(&answers, 2)["result"];
    assert_eq!(result["resultType"], "complete");
    let (text, failed) = tool_text(answer_for(&answers, 2));
    assert_eq!(text, "say hi\n");
    assert!(!failed);

    let refused = json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/list",
        "params": { "_meta": modern_meta("2030-01-01") },
    })
    .to_string();
    let (status, output) = finish(spawn_worker(&root, "", None, &[refused]));
    assert!(status.success(), "future list ended with {status:?}");
    let answers = parse_answers(&output);
    assert_eq!(answer_for(&answers, 3)["error"]["code"], -32022);
}

/// Proves a client that closes stdin at once gets no answer and code 0.
///
/// Covers: rust-server/a-client-that-says-nothing
#[test]
fn a_client_that_says_nothing() {
    let root = project("silent");
    let (status, output) = finish(spawn_worker(&root, "", None, &[]));
    assert!(status.success(), "the worker ended with {status:?}");
    assert_eq!(
        parse_answers(&output),
        Vec::<Value>::new(),
        "no answer was printed"
    );
}

/// Proves the mcp feature's name and its one command's data.
///
/// Covers: rust-server/mcp-command-data
#[test]
fn mcp_command_data() {
    let feature = McpFeature::new(toolbox::registry);
    assert_eq!(feature.name(), "mcp");
    let commands = feature.commands();
    assert_eq!(commands.len(), 1);
    let command = &commands[0];
    assert_eq!(command.name, "mcp");
    assert_eq!(command.group, CommandGroup::SetupAndRunning);
    assert_eq!(
        command.summary,
        "serve the planning tools to an MCP client over stdio"
    );
    assert_eq!(command.usage, "[--cwd <dir>]");
    assert_eq!(command.access, Access::Local);
    assert_eq!(command.arguments, Vec::<osq_core::CommandArgument>::new());
    assert_eq!(command.options.len(), 1);
    assert_eq!(command.options[0].term, "--cwd <dir>");
    assert_eq!(
        command.options[0].description,
        "the project folder; defaults to the process folder"
    );
}

/// Proves the refusal rows of the mcp command.
///
/// Covers: rust-server/mcp-refusals
#[test]
fn mcp_refusals() {
    let root = scratch("refusals");
    let feature = McpFeature::new(toolbox::registry);
    toolbox::clear();
    for args in [
        vec!["--cwd".to_owned()],
        vec!["x".to_owned()],
        vec!["--cwd".to_owned(), "a".to_owned(), "b".to_owned()],
        vec!["--root".to_owned(), "a".to_owned()],
    ] {
        assert_eq!(
            feature.run(&Invocation::new(&root, "mcp", args.clone())),
            Err(FeatureError::usage("mcp", "expected [--cwd <dir>]")),
            "{args:?}"
        );
    }

    let missing = root.join("missing");
    let error = fs::read_dir(&missing).expect_err("the missing folder cannot open");
    assert_eq!(
        feature.run(&Invocation::new(
            &root,
            "mcp",
            vec!["--cwd".to_owned(), "missing".to_owned()]
        )),
        Err(FeatureError::failed(
            "mcp",
            format!("cannot open {}: {error}", missing.display())
        ))
    );

    let expected = format!(
        "no openspec folder in {}; run osq init first",
        root.display()
    );
    let (status, output) = finish(spawn_worker(&root, "", Some(&expected), &[]));
    assert!(status.success(), "the refusal worker ended with {status:?}");
    assert_eq!(parse_answers(&output), Vec::<Value>::new());

    assert_eq!(
        feature.run(&Invocation::new(&root, "serve", Vec::new())),
        Err(FeatureError::unknown_command("serve"))
    );
    assert!(toolbox::ran().is_empty(), "refusals ran no command");
}

/// Proves a configured server refuses before answering any message.
///
/// Covers: rust-server/a-configured-server
#[test]
fn a_configured_server() {
    let root = project("configured");
    let (status, output) = finish(spawn_worker(
        &root,
        "http://box/p/a",
        Some(CONFIGURED_SERVER),
        &[],
    ));
    assert!(
        status.success(),
        "the configured worker ended with {status:?}"
    );
    assert_eq!(
        parse_answers(&output),
        Vec::<Value>::new(),
        "no answer was printed"
    );
}
