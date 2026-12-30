//! Proves the HTTP taps: the token, the proof, the bodies, unsafe selectors,
//! and one tap at a time, all over a real socket.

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

/// The commands the feature ran, as their printed text.
static RUN_LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Sends once when the blocked tap's command starts.
static BLOCK_STARTED: Mutex<Option<Sender<()>>> = Mutex::new(None);
/// Releases the blocked tap's command; a timeout lets it end on its own.
static BLOCK_RELEASE: Mutex<Option<Receiver<()>>> = Mutex::new(None);

/// The test feature: answers `actions` with its input and prints commands.
struct Taps;

/// The registry the taps tests hand to dispatch.
fn registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(Taps)]
}

/// Waits for the test to release a blocked command, for at most five seconds.
fn block() {
    let sender = BLOCK_STARTED
        .lock()
        .expect("the started channel lock is held")
        .take();
    if let Some(sender) = sender {
        let _ = sender.send(());
    }
    let receiver = BLOCK_RELEASE
        .lock()
        .expect("the release channel lock is held")
        .take();
    if let Some(receiver) = receiver {
        let _ = receiver.recv_timeout(Duration::from_secs(5));
    }
}

/// Prints a command and its arguments, quoting arguments with whitespace.
fn printed(invocation: &Invocation) -> String {
    let mut text = invocation.command.clone();
    for argument in &invocation.args {
        text.push(' ');
        if argument.contains(char::is_whitespace) {
            text.push('"');
            text.push_str(argument);
            text.push('"');
        } else {
            text.push_str(argument);
        }
    }
    text.push('\n');
    text
}

impl Feature for Taps {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "taps"
    }

    /// The five commands a tap may run.
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new("approve", "approves", "<id>").with_access(Access::Human),
            Command::new("reject", "rejects", "<id>").with_access(Access::Human),
            Command::new("land", "lands", "<id>").with_access(Access::Human),
            Command::new("retry", "retries", "<id> <target>").with_access(Access::Human),
            Command::new("plan", "plans", "<id>").with_access(Access::Plan),
        ]
    }

    /// Prints the command and arguments, blocks, or panics as the selector says.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        if invocation.command == "approve" && invocation.args == ["block"] {
            block();
        }
        assert!(
            !invocation.args.iter().any(|argument| argument == "panics"),
            "the tap panics"
        );
        let text = printed(invocation);
        RUN_LOG
            .lock()
            .expect("the run log lock is held")
            .push(text.trim_end().to_owned());
        Ok(Output::text(text))
    }

    /// Offers the `actions` operation.
    fn operations(&self) -> Vec<Operation> {
        vec![Operation::new("actions", "answers actions").with_access(Access::Read)]
    }

    /// Answers `actions` with the input, or not found for change `404`.
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        if call.input.get("change").and_then(Value::as_str) == Some("404") {
            return Err(FeatureError::not_found("Change \"404\" was not found"));
        }
        Ok(Reply::json(call.input.clone()))
    }
}

/// Starts a server on an ephemeral loopback port with the given allowed hosts.
fn start(allowed_hosts: &[&str]) -> (HttpServer, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    let dispatch = Dispatch::new(registry, Project::at("/work/box"));
    let settings = HttpSettings {
        allowed_hosts: allowed_hosts
            .iter()
            .map(|host| (*host).to_owned())
            .collect(),
        max_calls: 8,
        dashboard: Dashboard::default(),
    };
    let server = HttpServer::start(listener, dispatch, settings).expect("the server starts");
    let address = server.address();
    (server, address)
}

/// The server's own loopback host header value.
fn own_host(address: SocketAddr) -> String {
    format!("127.0.0.1:{}", address.port())
}

/// The server's own origin header value.
fn own_origin(address: SocketAddr) -> String {
    format!("http://{}", own_host(address))
}

/// Sends one raw request with the given headers and optional text body.
fn send(
    address: SocketAddr,
    method: &str,
    path: &str,
    headers: &[(String, String)],
    body: Option<&str>,
) -> Response {
    let mut text = format!("{method} {path} HTTP/1.1\r\n");
    for (name, value) in headers {
        let _ = write!(text, "{name}: {value}\r\n");
    }
    if let Some(body) = body {
        let _ = write!(text, "Content-Length: {}\r\n", body.len());
    }
    text.push_str("Connection: close\r\n\r\n");
    if let Some(body) = body {
        text.push_str(body);
    }
    client::send(address, &text)
}

/// Sends a GET with the server's own Host and an optional Origin.
fn get(address: SocketAddr, path: &str, origin: Option<&str>) -> Response {
    let host = own_host(address);
    let Some(origin) = origin else {
        return client::request(address, "GET", path, &[("Host", &host)]);
    };
    let headers = vec![
        ("Host".to_owned(), host),
        ("Origin".to_owned(), origin.to_owned()),
    ];
    send(address, "GET", path, &headers, None)
}

/// The headers of a valid write to the server.
fn valid_headers(address: SocketAddr, token: &str) -> Vec<(String, String)> {
    vec![
        ("Host".to_owned(), own_host(address)),
        ("Origin".to_owned(), own_origin(address)),
        ("Content-Type".to_owned(), "application/json".to_owned()),
        ("X-Osq-Token".to_owned(), token.to_owned()),
    ]
}

/// Reads the write token from the change's actions document.
fn token_of(address: SocketAddr) -> String {
    let response = get(address, "/api/actions/1", None);
    assert_eq!(response.status, 200, "{}", response.body);
    let document: Value = serde_json::from_str(&response.body).expect("the answer is JSON");
    document["token"]
        .as_str()
        .expect("the actions document carries the token")
        .to_owned()
}

/// Sends a valid tap with the given body.
fn tap(address: SocketAddr, path: &str, token: &str, body: &str) -> Response {
    let headers = valid_headers(address, token);
    send(address, "POST", path, &headers, Some(body))
}

/// Asserts the JSON answer headers every response carries.
fn assert_json_headers(response: &Response) {
    assert_eq!(
        response.header("content-type"),
        Some("application/json; charset=utf-8")
    );
    assert_eq!(response.header("cache-control"), Some("no-store"));
    assert!(
        !response
            .headers
            .iter()
            .any(|(name, _)| name.starts_with("access-control-")),
        "no header may allow another origin"
    );
}

/// Replaces a header value, keeping the header's position and name.
fn replace_head(headers: &[(String, String)], name: &str, value: &str) -> Vec<(String, String)> {
    headers
        .iter()
        .map(|(key, old)| {
            if key.eq_ignore_ascii_case(name) {
                (key.clone(), value.to_owned())
            } else {
                (key.clone(), old.clone())
            }
        })
        .collect()
}

/// Removes every header with the given name.
fn without_head(headers: &[(String, String)], name: &str) -> Vec<(String, String)> {
    headers
        .iter()
        .filter(|(key, _)| !key.eq_ignore_ascii_case(name))
        .cloned()
        .collect()
}

/// Proves two starts make two distinct 64-hex-digit tokens with distinct halves.
///
/// Covers: rust-server/a-token-for-each-start
#[test]
fn a_token_for_each_start() {
    let (_first, first_address) = start(&[]);
    let (_second, second_address) = start(&[]);
    let first = token_of(first_address);
    let second = token_of(second_address);
    for token in [&first, &second] {
        assert_eq!(token.len(), 64, "{token}");
        assert!(
            token
                .chars()
                .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character)),
            "lower-case hex: {token}"
        );
    }
    assert_ne!(first, second);
    assert_ne!(&first[..32], &first[32..]);
}

/// Proves the actions GET paths, their origins, errors and the PUT refusal.
///
/// Covers: rust-server/actions-with-the-token
#[test]
fn actions_with_the_token() {
    let (_server, address) = start(&[]);
    let own = own_origin(address);
    let first = get(address, "/api/actions/1", Some(&own));
    assert_eq!(first.status, 200, "{}", first.body);
    assert_json_headers(&first);
    let document: Value = serde_json::from_str(&first.body).expect("the answer is JSON");
    let token = document["token"]
        .as_str()
        .expect("the document carries the token");
    assert_eq!(token.len(), 64);
    assert_eq!(document["change"], json!("1"));

    let prefixed = get(address, "/p/box/api/actions/1", None);
    assert_eq!(prefixed.status, 200, "{}", prefixed.body);
    let prefixed_document: Value =
        serde_json::from_str(&prefixed.body).expect("the answer is JSON");
    assert_eq!(prefixed_document["change"], json!("1"));
    assert_eq!(prefixed_document["token"], json!(token));

    let evil = get(address, "/api/actions/1", Some("https://evil.example"));
    assert_eq!(evil.status, 403, "{}", evil.body);
    assert_eq!(evil.body, r#"{"error":"request refused"}"#);

    let missing = get(address, "/api/actions/404", Some(&own));
    assert_eq!(missing.status, 404, "{}", missing.body);
    assert_eq!(missing.body, r#"{"error":"Change \"404\" was not found"}"#);

    let other = get(address, "/p/other/api/actions/1", Some(&own));
    assert_eq!(other.status, 404, "{}", other.body);
    assert_eq!(other.body, r#"{"error":"not found"}"#);

    let headers = vec![("Host".to_owned(), own_host(address))];
    let put = send(address, "PUT", "/api/actions/1", &headers, None);
    assert_eq!(put.status, 405, "{}", put.body);
    assert_eq!(put.header("allow"), Some("GET, HEAD, POST"));
    assert_eq!(put.body, r#"{"error":"method not allowed"}"#);

    for path in ["/api/actions/", "/api/actions/a/b"] {
        let not_tap = send(address, "POST", path, &headers, None);
        assert_eq!(not_tap.status, 405, "{path}: {}", not_tap.body);
        assert_eq!(not_tap.header("allow"), Some("GET, HEAD"));
    }
}

/// Proves a second tap gets 409 while a body refusal and a panic free the slot.
///
/// Covers: rust-server/one-tap-at-a-time
#[test]
fn one_tap_at_a_time() {
    let (_server, address) = start(&[]);
    let token = token_of(address);
    let (started_sender, started_receiver) = mpsc::channel();
    let (release_sender, release_receiver) = mpsc::channel();
    *BLOCK_STARTED.lock().expect("the started lock is held") = Some(started_sender);
    *BLOCK_RELEASE.lock().expect("the release lock is held") = Some(release_receiver);

    let first_token = token.clone();
    let first = thread::spawn(move || {
        tap(
            address,
            "/api/actions/block",
            &first_token,
            r#"{"verb":"approve"}"#,
        )
    });
    started_receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the first tap starts");

    let busy = tap(
        address,
        "/p/box/api/actions/block",
        &token,
        r#"{"verb":"approve"}"#,
    );
    assert_eq!(busy.status, 409, "{}", busy.body);
    assert_eq!(busy.body, r#"{"error":"another action is running"}"#);

    release_sender.send(()).expect("the first tap is released");
    let first_answer = first.join().expect("the first client ends");
    assert_eq!(first_answer.status, 200, "{}", first_answer.body);

    let bad_body = tap(address, "/api/actions/7", &token, "{");
    assert_eq!(bad_body.status, 400, "{}", bad_body.body);
    assert_eq!(bad_body.body, r#"{"error":"body is not valid JSON"}"#);

    let panicked = tap(
        address,
        "/api/actions/panics",
        &token,
        r#"{"verb":"approve"}"#,
    );
    assert_eq!(panicked.status, 500, "{}", panicked.body);
    assert_eq!(panicked.body, r#"{"error":"the call stopped"}"#);

    let valid = tap(address, "/api/actions/7", &token, r#"{"verb":"land"}"#);
    assert_eq!(valid.status, 200, "{}", valid.body);
}

/// Proves each unproven header change gets 403 and runs no command.
///
/// Covers: rust-server/a-write-without-proof
#[test]
fn a_write_without_proof() {
    let (_server, address) = start(&[]);
    let token = token_of(address);
    let valid = valid_headers(address, &token);
    let port = address.port();
    let other_port = if port == u16::MAX { 1 } else { port + 1 };

    let mut cases: Vec<Vec<(String, String)>> = Vec::new();
    cases.push(without_head(&valid, "Origin"));
    for origin in [
        "https://evil.example".to_owned(),
        "null".to_owned(),
        format!("http://127.0.0.1:{other_port}"),
        format!("ftp://127.0.0.1:{port}"),
    ] {
        cases.push(replace_head(&valid, "Origin", &origin));
    }
    let mut doubled = valid.clone();
    doubled.push(("Origin".to_owned(), own_origin(address)));
    cases.push(doubled);

    cases.push(without_head(&valid, "Content-Type"));
    cases.push(replace_head(&valid, "Content-Type", "text/plain"));

    cases.push(without_head(&valid, "X-Osq-Token"));
    cases.push(replace_head(&valid, "X-Osq-Token", ""));
    cases.push(replace_head(&valid, "X-Osq-Token", &token[..63]));
    cases.push(replace_head(&valid, "X-Osq-Token", &format!("{token}0")));
    let mut last = token.as_bytes().to_vec();
    let last_index = last.len() - 1;
    last[last_index] ^= 1;
    let last = String::from_utf8(last).expect("the changed token is UTF-8");
    cases.push(replace_head(&valid, "X-Osq-Token", &last));
    let mut two = token.as_bytes().to_vec();
    two[0] ^= 1;
    two[1] ^= 1;
    let two = String::from_utf8(two).expect("the changed token is UTF-8");
    cases.push(replace_head(&valid, "X-Osq-Token", &two));

    for headers in cases {
        let response = send(
            address,
            "POST",
            "/api/actions/proof",
            &headers,
            Some(r#"{"verb":"approve"}"#),
        );
        assert_eq!(response.status, 403, "{}", response.body);
        assert_eq!(response.body, r#"{"error":"write request refused"}"#);
    }
    let log = RUN_LOG.lock().expect("the run log lock is held");
    assert!(
        !log.iter().any(|line| line == "approve proof"),
        "no command ran: {log:?}"
    );
}

/// Proves a tap through a configured host and JSON media type runs.
///
/// Covers: rust-server/a-write-through-a-proxy
#[test]
fn a_write_through_a_proxy() {
    let (_server, address) = start(&["box.example.ts.net"]);
    let token = token_of(address);
    let headers = vec![
        ("Host".to_owned(), "box.example.ts.net".to_owned()),
        ("Origin".to_owned(), "https://box.example.ts.net".to_owned()),
        (
            "Content-Type".to_owned(),
            "Application/JSON ; charset=utf-8".to_owned(),
        ),
        ("X-Osq-Token".to_owned(), token.clone()),
    ];
    let ok = send(
        address,
        "POST",
        "/api/actions/7",
        &headers,
        Some(r#"{"verb":"approve"}"#),
    );
    assert_eq!(ok.status, 200, "{}", ok.body);
    let document: Value = serde_json::from_str(&ok.body).expect("the answer is JSON");
    assert_eq!(document["exitCode"], json!(0));
    assert_eq!(document["stdout"], json!("approve 7\n"));

    let second = send(
        address,
        "POST",
        "/api/changes/1",
        &headers,
        Some(r#"{"verb":"approve"}"#),
    );
    assert_eq!(second.status, 405, "{}", second.body);
    assert_eq!(second.header("allow"), Some("GET, HEAD"));
}

/// Proves every body row of a tap runs or is refused with its text.
///
/// Covers: rust-server/bodies-of-a-tap
#[test]
fn bodies_of_a_tap() {
    let (_server, address) = start(&[]);
    let token = token_of(address);
    let rows: Vec<(&str, Result<&str, &str>)> = vec![
        (r#"{"verb":"approve"}"#, Ok("approve 7")),
        (
            r#"{"verb":"approve","opened":["rules_path"]}"#,
            Ok("approve 7"),
        ),
        (
            r#"{"verb":"approve","opened":"rules_path"}"#,
            Err("approve opened must be a list of strings"),
        ),
        (
            r#"{"verb":"approve","opened":[7]}"#,
            Err("approve opened must be a list of strings"),
        ),
        (r#"{"verb":"land"}"#, Ok("land 7")),
        (
            r#"{"verb":"reject","reason":"--no"}"#,
            Ok("reject 7 --reason --no"),
        ),
        (
            r#"{"verb":"reject"}"#,
            Err("reject requires a non-empty string reason"),
        ),
        (
            r#"{"verb":"reject","reason":""}"#,
            Err("reject requires a non-empty string reason"),
        ),
        (r#"{"verb":"retry","target":"2"}"#, Ok("retry 7 2")),
        (
            r#"{"verb":"retry","target":2}"#,
            Err("retry requires a non-empty string target"),
        ),
        (r#"{"verb":"plan"}"#, Ok("plan 7 --run")),
        (
            r#"{"verb":"plan","notes":"use it"}"#,
            Ok("plan 7 --run --notes \"use it\""),
        ),
        (
            r#"{"verb":"plan","notes":""}"#,
            Err("plan notes must be a non-empty string"),
        ),
        (
            r#"{"verb":"sync"}"#,
            Err("verb must be approve, land, reject, retry, or plan"),
        ),
        (
            "{}",
            Err("verb must be approve, land, reject, retry, or plan"),
        ),
        ("[]", Err("body must be a JSON object")),
        ("{", Err("body is not valid JSON")),
    ];
    for (body, expected) in rows {
        let response = tap(address, "/api/actions/7", &token, body);
        match expected {
            Ok(command) => assert_tap_output(&response, command),
            Err(message) => assert_tap_error(&response, message),
        }
    }

    let reason = "x".repeat(500_000);
    let body = json!({"verb": "reject", "reason": reason}).to_string();
    let long = tap(address, "/api/actions/7", &token, &body);
    assert_tap_output(&long, &format!("reject 7 --reason {reason}"));

    let huge = " ".repeat(1024 * 1024 + 1);
    let too_big = tap(address, "/api/actions/7", &token, &huge);
    assert_tap_error(&too_big, "body does not read");
}

/// Asserts a tap's 200 answer printed exactly one command line.
fn assert_tap_output(response: &Response, command: &str) {
    assert_eq!(response.status, 200, "{}", response.body);
    let document: Value = serde_json::from_str(&response.body).expect("the answer is JSON");
    assert_eq!(document["exitCode"], json!(0));
    assert_eq!(document["stderr"], json!(""));
    assert_eq!(document["error"], Value::Null);
    assert_eq!(
        document["stdout"].as_str().expect("stdout is text"),
        format!("{command}\n")
    );
}

/// Asserts a refused tap's 400 answer carries the expected error text.
fn assert_tap_error(response: &Response, message: &str) {
    assert_eq!(response.status, 400, "{}", response.body);
    let document: Value = serde_json::from_str(&response.body).expect("the answer is JSON");
    assert_eq!(document, json!({"error": message}));
}

/// Proves GET and POST refuse every unsafe change selector the table lists.
///
/// Covers: rust-server/unsafe-selectors
#[test]
fn unsafe_selectors() {
    let (_server, address) = start(&[]);
    let token = token_of(address);
    let selectors = [
        "--base-ok",
        "a%2Fb",
        "a%5Cb",
        "%2E%2E",
        "%2E",
        "a%00",
        "%FF",
    ];
    for selector in selectors {
        let path = format!("/api/actions/{selector}");
        let got = get(address, &path, None);
        assert_eq!(got.status, 400, "GET {selector}: {}", got.body);
        assert_eq!(got.body, r#"{"error":"unsafe change selector"}"#);
        assert_json_headers(&got);

        let posted = tap(address, &path, &token, r#"{"verb":"approve"}"#);
        assert_eq!(posted.status, 400, "POST {selector}: {}", posted.body);
        assert_eq!(posted.body, r#"{"error":"unsafe change selector"}"#);
    }
    for (selector, change) in [
        ("%31", "1"),
        ("%37", "7"),
        ("%6a", "j"),
        ("%6b", "k"),
        ("%4B", "K"),
        ("%2531", "%31"),
    ] {
        let response = get(address, &format!("/api/actions/{selector}"), None);
        assert_eq!(response.status, 200, "GET {selector}: {}", response.body);
        let document: Value = serde_json::from_str(&response.body).expect("the answer is JSON");
        assert_eq!(document["change"], json!(change), "GET {selector}");
    }
}
