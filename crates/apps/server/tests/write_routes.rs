//! Proves operations that write over HTTP: the token, the proof, the body as
//! the input and the wait for the project's turn.

mod client;

use std::fmt::Write as _;
use std::net::{SocketAddr, TcpListener};
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use osq_core::{
    Access, Call, Command, Feature, FeatureError, Invocation, Operation, Output, Reply,
};
use osq_server::{Dashboard, Dispatch, HttpServer, HttpSettings, Project};
use serde_json::{Value, json};

use client::Response;

/// Sends once when the blocked command starts.
static STARTED: Mutex<Option<Sender<()>>> = Mutex::new(None);
/// Releases the blocked command; a timeout lets it end on its own.
static RELEASE: Mutex<Option<Receiver<()>>> = Mutex::new(None);
/// What ran, in the order it ended.
static ENDED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// A feature with one operation of each access at a path, and a slow approve.
struct Writer;

impl Feature for Writer {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "writer"
    }

    /// The command of a tap.
    fn commands(&self) -> Vec<Command> {
        vec![Command::new("approve", "approves", "<id>").with_access(Access::Human)]
    }

    /// Waits for the test, for at most five seconds.
    fn run(&self, _invocation: &Invocation) -> Result<Output, FeatureError> {
        if let Some(sender) = STARTED.lock().expect("the lock is held").take() {
            let _ = sender.send(());
        }
        if let Some(receiver) = RELEASE.lock().expect("the lock is held").take() {
            let _ = receiver.recv_timeout(Duration::from_secs(5));
        }
        note("approve");
        Ok(Output::text("approved\n"))
    }

    /// The operations, all with a path.
    fn operations(&self) -> Vec<Operation> {
        vec![
            Operation::new("actions", "answers actions").with_access(Access::Read),
            Operation::new("read", "reads")
                .with_access(Access::Read)
                .at_path("read"),
            Operation::new("start", "starts")
                .with_access(Access::Plan)
                .at_path("start"),
            Operation::new("add", "adds")
                .with_access(Access::Human)
                .at_path("lists/{list}/items"),
            Operation::new("stay", "stays local").at_path("stay"),
        ]
    }

    /// Answers with the operation and input, or a conflict for the title `no`.
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        if call.input.get("title").and_then(Value::as_str) == Some("no") {
            return Err(FeatureError::conflict("taken already"));
        }
        if call.input.get("title").and_then(Value::as_str) == Some("waits") {
            note("start");
        }
        Ok(Reply::json(
            json!({ "operation": call.operation, "input": call.input }),
        ))
    }
}

/// Notes what ran.
fn note(what: &str) {
    ENDED
        .lock()
        .expect("the lock is held")
        .push(what.to_owned());
}

/// The registry the tests hand to dispatch.
fn registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(Writer)]
}

/// Starts a local server for the project `box` on a free loopback port.
fn start() -> (HttpServer, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    let settings = HttpSettings {
        allowed_hosts: Vec::new(),
        max_calls: 8,
        dashboard: Dashboard::default(),
    };
    let dispatch = Dispatch::new(registry, Project::at("/work/box"));
    let server = HttpServer::start(listener, dispatch, settings).expect("the server starts");
    let address = server.address();
    (server, address)
}

/// Sends one request with the server's own host and these further headers.
fn send(
    address: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Response {
    let mut text = format!("{method} {path} HTTP/1.1\r\nHost: {address}\r\n");
    for (name, value) in headers {
        let _ = write!(text, "{name}: {value}\r\n");
    }
    let _ = write!(
        text,
        "Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    client::send(address, &text)
}

/// Reads the write token the path gives.
fn token(address: SocketAddr, path: &str) -> String {
    let host = address.to_string();
    let response = client::request(address, "GET", path, &[("Host", &host)]);
    assert_eq!(response.status, 200, "{path}: {}", response.body);
    let document: Value = serde_json::from_str(&response.body).expect("the answer is JSON");
    let members = document.as_object().expect("the answer is an object");
    assert_eq!(members.len(), 1, "{path} gives the token alone");
    document["token"]
        .as_str()
        .expect("the answer holds the token")
        .to_owned()
}

/// Posts a body to a path with a valid proof.
fn post(address: SocketAddr, token: &str, path: &str, body: &str) -> Response {
    let origin = format!("http://{address}");
    send(
        address,
        "POST",
        path,
        &[
            ("Origin", &origin),
            ("Content-Type", "application/json"),
            ("X-Osq-Token", token),
        ],
        body,
    )
}

/// Proves every row of "A write by an operation".
///
/// Covers: rust-server/a-write-by-an-operation
#[test]
fn a_write_by_an_operation() {
    let (_server, address) = start();
    let proof = token(address, "/api/start");
    assert_eq!(proof.len(), 64, "the write token");
    assert_eq!(token(address, "/p/box/api/lists/a/items"), proof);
    let long = format!("{{\"title\":\"{}\"}}", "a".repeat(1024 * 1024));
    let rows = [
        (
            "/api/start",
            r#"{"title":"New"}"#,
            200,
            r#"{"input":{"title":"New"},"operation":"start"}"#,
        ),
        (
            "/p/box/api/lists/a%20b/items",
            r#"{"list":"other","text":"x"}"#,
            200,
            r#"{"input":{"list":"a b","text":"x"},"operation":"add"}"#,
        ),
        (
            "/api/start",
            r#"{"title":"no"}"#,
            409,
            r#"{"error":"taken already"}"#,
        ),
        (
            "/api/start",
            "[]",
            400,
            r#"{"error":"body must be a JSON object"}"#,
        ),
        (
            "/api/start",
            "{",
            400,
            r#"{"error":"body is not valid JSON"}"#,
        ),
        (
            "/api/start",
            &long,
            400,
            r#"{"error":"body does not read"}"#,
        ),
        ("/api/stay", "{}", 403, r#"{"error":"not allowed: stay"}"#),
    ];
    for (path, body, status, answer) in rows {
        let response = post(address, &proof, path, body);
        let start: String = body.chars().take(30).collect();
        assert_eq!(response.status, status, "{path} {start}: {}", response.body);
        assert_eq!(response.body, answer, "{path} {start}");
    }
}

/// Proves every row of "An operation that is not written to".
///
/// Covers: rust-server/refused-writes-of-an-operation
#[test]
fn refused_writes_of_an_operation() {
    let (_server, address) = start();
    let proof = token(address, "/api/start");
    for path in [
        "/api/read",
        "/api/start/more",
        "/api/lists/a",
        "/api/lists/a/others",
        "/p/other/api/start",
    ] {
        let response = post(address, &proof, path, "{}");
        assert_eq!(response.status, 405, "{path}");
        assert_eq!(response.header("allow"), Some("GET, HEAD"), "{path}");
    }
    let put = send(address, "PUT", "/api/start", &[], "{}");
    assert_eq!(put.status, 405);
    assert_eq!(put.header("allow"), Some("GET, HEAD, POST"));
    let wrong = post(address, &"0".repeat(64), "/api/start", "{}");
    assert_eq!(wrong.status, 403);
    assert_eq!(wrong.body, r#"{"error":"write request refused"}"#);
    let foreign = [("Origin", "https://evil.example")];
    let read = send(address, "GET", "/api/start", &foreign, "");
    assert_eq!(read.status, 403);
    assert_eq!(read.body, r#"{"error":"request refused"}"#);
}

/// Proves "A write waits for a tap".
///
/// Covers: rust-server/a-write-waits-for-a-tap
#[test]
fn a_write_waits_for_a_tap() {
    let (_server, address) = start();
    let proof = token(address, "/api/start");
    let (started, has_started) = mpsc::channel();
    let (release, released) = mpsc::channel();
    *STARTED.lock().expect("the lock is held") = Some(started);
    *RELEASE.lock().expect("the lock is held") = Some(released);
    let tap_proof = proof.clone();
    let tap = thread::spawn(move || {
        post(
            address,
            &tap_proof,
            "/api/actions/1",
            r#"{"verb":"approve"}"#,
        )
    });
    has_started
        .recv_timeout(Duration::from_secs(5))
        .expect("the tap's command starts");
    let write = thread::spawn(move || post(address, &proof, "/api/start", r#"{"title":"waits"}"#));
    thread::sleep(Duration::from_millis(200));
    assert!(
        ENDED.lock().expect("the lock is held").is_empty(),
        "nothing ends while the tap runs"
    );
    release.send(()).expect("the tap is released");
    assert_eq!(tap.join().expect("the tap answers").status, 200);
    assert_eq!(write.join().expect("the write answers").status, 200);
    assert_eq!(
        *ENDED.lock().expect("the lock is held"),
        ["approve", "start"]
    );
}
