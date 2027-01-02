//! Proves the registry's served operations and the binary's served inbox.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command as ProcessCommand, Stdio};
use std::time::Duration;

use osq_cli::features;
use osq_core::Access;
use serde_json::{Value, json};

/// The path of the built binary under test.
const BINARY: &str = env!("CARGO_BIN_EXE_osq");

/// How many seconds the `timeout` wrapper gives the server child.
const TIMEOUT_SECONDS: &str = "20";

/// How long one HTTP answer may take before the test fails.
const READ_TIMEOUT: Duration = Duration::from_secs(5);

/// The directory of the project waiting for approval.
const PROJECT: &str = "box";

/// The single scenario's project root and home folder.
struct Scratch {
    /// The project folder, named `box`.
    root: PathBuf,
    /// The private home folder both binary runs use.
    home: PathBuf,
}

/// The server child started through `timeout`.
struct ServerProcess {
    /// The `timeout` process that passes a termination on to the server.
    child: Child,
}

impl ServerProcess {
    /// Starts `serve --port 0` under `timeout 20` with its own home.
    fn start(scratch: &Scratch) -> Self {
        let child = ProcessCommand::new("timeout")
            .arg(TIMEOUT_SECONDS)
            .arg(BINARY)
            .args(["serve", "--port", "0"])
            .current_dir(&scratch.root)
            .env("HOME", &scratch.home)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the server starts");
        Self { child }
    }

    /// Reads the loopback address the server prints on stdout.
    fn address(&mut self) -> SocketAddr {
        let stdout = self.child.stdout.take().expect("stdout is piped");
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .expect("the address line is read");
        let trimmed = line.trim();
        let rest = trimmed
            .strip_prefix("http://")
            .expect("the address starts with http://");
        let host = rest
            .strip_suffix('/')
            .expect("the address line ends with /");
        host.parse().expect("the address is a socket address")
    }
}

impl Drop for ServerProcess {
    /// Sends a termination through `kill` to `timeout`, which passes it on.
    fn drop(&mut self) {
        let pid = self.child.id().to_string();
        let _ = ProcessCommand::new("kill")
            .args(["-s", "TERM", &pid])
            .status();
        let _ = self.child.wait();
    }
}

/// One parsed HTTP answer.
struct Answer {
    /// The answer's status code.
    status: u16,
    /// The answer's body text.
    body: String,
}

/// Builds the scratch project `box` with change `001-first` awaiting approval.
fn scratch(name: &str) -> Scratch {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&base);
    let root = base.join(PROJECT);
    let home = base.join("home");
    fs::create_dir_all(&home).expect("the scratch home is created");
    write(
        &root.join("openspec/changes/001-first/proposal.md"),
        "---\ntitle: The first change\nverify: cargo test\n---\n## Goal\n\nFirst.\n",
    );
    Scratch { root, home }
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Sends a GET for `path` with the server's loopback host and reads the answer.
fn get(address: SocketAddr, path: &str) -> Answer {
    let mut stream = TcpStream::connect(address).expect("the server accepts the client");
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .expect("the read timeout is set");
    let host = format!("127.0.0.1:{}", address.port());
    let request = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    stream
        .write_all(request.as_bytes())
        .expect("the request is written");
    stream.flush().expect("the request is flushed");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).expect("the answer is read");
    parse_answer(&raw)
}

/// Sends a POST as osq's own page does and reads the answer.
fn post(address: SocketAddr, path: &str, token: &str, body: &str) -> Answer {
    let mut stream = TcpStream::connect(address).expect("the server accepts the client");
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .expect("the read timeout is set");
    let host = format!("127.0.0.1:{}", address.port());
    let origin = format!("http://{host}");
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: {host}\r\nOrigin: {origin}\r\nContent-Type: application/json\r\nX-Osq-Token: {token}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(request.as_bytes())
        .expect("the request is written");
    stream.flush().expect("the request is flushed");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).expect("the answer is read");
    parse_answer(&raw)
}

/// Splits a raw HTTP answer into its status code and body.
fn parse_answer(raw: &str) -> Answer {
    let (head, body) = raw
        .split_once("\r\n\r\n")
        .expect("the answer has a head and a body");
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|text| text.parse().ok())
        .expect("the status line holds a number");
    Answer {
        status,
        body: body.to_owned(),
    }
}

/// Runs the binary with `--json` in the scratch folder and home.
fn run_json(scratch: &Scratch) -> Value {
    let output = ProcessCommand::new(BINARY)
        .arg("--json")
        .current_dir(&scratch.root)
        .env("HOME", &scratch.home)
        .output()
        .expect("the binary runs");
    assert_eq!(output.status.code(), Some(0), "the binary exits 0");
    assert!(output.stderr.is_empty(), "no stderr");
    serde_json::from_slice(&output.stdout).expect("the binary prints JSON")
}

/// Proves the registry's served operations and their paths.
///
/// Covers: rust-cli/operations-of-the-registry
#[test]
fn operations_of_the_registry() {
    let operations: Vec<_> = features()
        .iter()
        .flat_map(|feature| feature.operations())
        .collect();
    let rows: Vec<(&str, Access, Option<&str>)> = operations
        .iter()
        .map(|operation| {
            (
                operation.name.as_str(),
                operation.access,
                operation.path.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("list_files", Access::Read, None),
            ("read_file", Access::Read, None),
            ("write_file", Access::Plan, None),
            ("edit_file", Access::Plan, None),
            ("delete_file", Access::Plan, None),
            ("read_files", Access::Read, None),
            ("replace_files", Access::Plan, None),
            ("start_change", Access::Plan, Some("new-change")),
            ("talk", Access::Read, Some("changes/{change}/talk")),
            ("inbox", Access::Read, Some("inbox")),
            ("report", Access::Read, Some("report")),
            ("steps", Access::Read, Some("steps")),
            ("change", Access::Read, Some("changes/{change}")),
            ("graph", Access::Read, Some("graph")),
            ("actions", Access::Read, None),
            ("setup", Access::Read, Some("setup")),
            ("docs", Access::Read, Some("docs")),
            ("links", Access::Read, Some("links")),
        ]
    );
}

/// Proves `serve --port 0` answers the inbox like `--json` does.
///
/// Covers: rust-cli/the-served-inbox
#[test]
fn the_served_inbox() {
    let scratch = scratch("serve_cli_the_served_inbox");
    let mut server = ServerProcess::start(&scratch);
    let address = server.address();
    let answer = get(address, &format!("/p/{PROJECT}/api/inbox"));
    assert_eq!(answer.status, 200, "the inbox route answers");
    let answered: Value = serde_json::from_str(&answer.body).expect("the answer is JSON");
    drop(server);
    let expected = run_json(&scratch);
    assert_eq!(answered, expected, "the server and --json agree");
    let needs_you = expected["needsYou"]
        .as_array()
        .expect("needsYou is an array");
    assert!(
        needs_you
            .iter()
            .any(|item| item["change"]["id"] == json!("001")),
        "change 001 waits in needsYou: {needs_you:?}"
    );
}

/// Proves the server answers the report like `report --json` does.
///
/// Covers: rust-cli/the-served-report
#[test]
fn the_served_report() {
    let scratch = scratch("serve_cli_the_served_report");
    let mut server = ServerProcess::start(&scratch);
    let address = server.address();
    let answer = get(address, &format!("/p/{PROJECT}/api/report"));
    drop(server);
    assert_eq!(answer.status, 200, "the report route answers");
    let report: Value = serde_json::from_str(&answer.body).expect("the answer is JSON");
    assert_eq!(report["specs"]["active"], json!(1));
}

/// Proves the server answers one change's document and refuses an unknown id.
///
/// Covers: rust-cli/the-served-change
#[test]
fn the_served_change() {
    let scratch = scratch("serve_cli_the_served_change");
    let mut server = ServerProcess::start(&scratch);
    let address = server.address();
    let answer = get(address, &format!("/p/{PROJECT}/api/changes/1"));
    assert_eq!(answer.status, 200, "the change route answers");
    let document: Value = serde_json::from_str(&answer.body).expect("the answer is JSON");
    assert_eq!(document["folderKey"], json!("001-first"));
    assert_eq!(document["id"], json!(1));
    assert_eq!(document["slug"], json!("first"));
    assert_eq!(document["title"], json!("The first change"));
    assert_eq!(document["nextStep"]["state"], json!("ready-for-approval"));
    let missing = get(address, &format!("/p/{PROJECT}/api/changes/099"));
    drop(server);
    assert_eq!(missing.status, 404, "an unknown change is refused");
    assert_eq!(missing.body, r#"{"error":"Change \"099\" was not found"}"#);
}

/// Proves the server answers the graph document.
///
/// Covers: rust-cli/the-served-graph
#[test]
fn the_served_graph() {
    let scratch = scratch("serve_cli_the_served_graph");
    let mut server = ServerProcess::start(&scratch);
    let address = server.address();
    let answer = get(address, &format!("/p/{PROJECT}/api/graph"));
    drop(server);
    assert_eq!(answer.status, 200, "the graph route answers");
    let graph: Value = serde_json::from_str(&answer.body).expect("the answer is JSON");
    assert_eq!(graph["changes"][0]["folderKey"], json!("001-first"));
}

/// Proves the server answers the docs document.
///
/// Covers: rust-cli/the-served-docs
#[test]
fn the_served_docs() {
    let scratch = scratch("serve_cli_the_served_docs");
    let mut server = ServerProcess::start(&scratch);
    let address = server.address();
    let answer = get(address, &format!("/p/{PROJECT}/api/docs"));
    drop(server);
    assert_eq!(answer.status, 200, "the docs route answers");
    let document: Value = serde_json::from_str(&answer.body).expect("the answer is JSON");
    assert_eq!(document["capabilities"], json!([]));
}

/// Proves a served tap lists approve and rejects the change with its reason.
///
/// Covers: rust-cli/a-served-tap
#[test]
fn a_served_tap() {
    let scratch = scratch("serve_cli_a_served_tap");
    let mut server = ServerProcess::start(&scratch);
    let address = server.address();
    let actions_answer = get(address, &format!("/p/{PROJECT}/api/actions/1"));
    assert_eq!(actions_answer.status, 200, "{}", actions_answer.body);
    let actions: Value = serde_json::from_str(&actions_answer.body).expect("the answer is JSON");
    let token = actions["token"]
        .as_str()
        .expect("the actions document carries the token")
        .to_owned();
    let offered = actions["actions"].as_array().expect("actions is an array");
    assert_eq!(offered.len(), 1, "{offered:?}");
    assert_eq!(offered[0]["verb"], json!("approve"));

    let body = r#"{"verb":"reject","reason":"not now"}"#;
    let posted = post(
        address,
        &format!("/p/{PROJECT}/api/actions/1"),
        &token,
        body,
    );
    assert_eq!(posted.status, 200, "{}", posted.body);
    let result: Value = serde_json::from_str(&posted.body).expect("the answer is JSON");
    assert_eq!(result["exitCode"], json!(0));
    drop(server);

    let rejected = scratch
        .root
        .join("openspec")
        .join("changes")
        .join("rejected")
        .join("001-first");
    assert!(rejected.is_dir(), "the change moved into rejected");
    let marker = fs::read_to_string(rejected.join(".run").join("rejected.md"))
        .expect("the rejection marker is written");
    assert!(marker.contains("not now"), "{marker}");
    let events = fs::read_to_string(rejected.join(".run").join("events").join("change.jsonl"))
        .expect("the rejection event is written");
    assert!(events.contains(r#""reason":"not now""#), "{events}");
}
