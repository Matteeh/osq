//! Proves forwarded commands and the two remote paths over a real socket.

mod client;

use std::fmt::Write as _;
use std::net::{SocketAddr, TcpListener};
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use osq_core::{
    Access, Call, Command, Feature, FeatureError, Invocation, Operation, Output, Printed, Reply,
};
use osq_server::{
    Caller, CommandLine, Dashboard, Dispatch, DispatchError, HttpServer, HttpSettings, Project,
};
use serde_json::{Value, json};

use client::Response;

/// Sends once when a blocked remote command starts.
static BLOCK_STARTED: Mutex<Option<Sender<()>>> = Mutex::new(None);
/// Releases the blocked remote command; a timeout lets it end on its own.
static BLOCK_RELEASE: Mutex<Option<Receiver<()>>> = Mutex::new(None);
/// The inputs the plan files feature received, in order.
static PLAN_CALLS: Mutex<Vec<Value>> = Mutex::new(Vec::new());

/// The error text for a missing or mistyped commands body.
const BAD_COMMAND_BODY: &str = "body must be {\"command\": \"<name>\", \"args\": [\"<text>\"]}";
/// The approved-change refusal the plan files feature gives for change 9.
const APPROVED: &str = "change 009 is approved; only an unapproved change's files move";
/// The stderr line `land` prints before its failure.
const LAND_LINE: &str = "working";

/// The test feature that prints commands, fails and panics `land`, and
/// answers the operations the remote paths call.
struct Remote;

/// The registry that hands the remote feature to dispatch.
fn remote() -> Vec<Box<dyn Feature>> {
    vec![Box::new(Remote)]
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

/// The printed output of a normal command: its name, args joined by `|`, code 3.
fn printed_command(invocation: &Invocation) -> Output {
    Output::with_code(
        format!("{} {}\n", invocation.command, invocation.args.join("|")),
        3,
    )
}

impl Feature for Remote {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "remote"
    }

    /// The four commands of the access table and a local status argument.
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new("status", "prints status", "")
                .with_access(Access::Read)
                .with_local_argument("--local"),
            Command::new("plan", "plans", "").with_access(Access::Plan),
            Command::new("land", "lands", "").with_access(Access::Human),
            Command::new("watch", "watches", "").with_access(Access::Local),
        ]
    }

    /// Prints normal commands, blocks or panics `land`, and fails it otherwise.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        assert_eq!(invocation.root, std::path::Path::new("/work/box"));
        if invocation.command == "land" {
            assert!(
                !invocation.args.iter().any(|argument| argument == "panics"),
                "the remote land panics"
            );
            if invocation.args.iter().any(|argument| argument == "block") {
                block();
            }
            if !invocation.args.iter().any(|argument| argument == "1") {
                return Err(FeatureError::failed("land", "not archived").with_stderr([LAND_LINE]));
            }
        }
        Ok(printed_command(invocation))
    }

    /// Offers the actions and plan file set operations.
    fn operations(&self) -> Vec<Operation> {
        vec![
            Operation::new("actions", "answers actions").with_access(Access::Read),
            Operation::new("read_files", "reads files").with_access(Access::Read),
            Operation::new("replace_files", "replaces files").with_access(Access::Plan),
        ]
    }

    /// Echoes actions and answers the two plan file set operations.
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        match call.operation.as_str() {
            "actions" => Ok(Reply::json(call.input.clone())),
            "read_files" => Ok(Reply::json(
                json!({"folder": "001-one", "files": {"proposal.md": "x"}}),
            )),
            "replace_files" => Ok(Reply::json(json!({"folder": "001-one", "files": 1}))),
            other => Err(FeatureError::unknown_operation(other)),
        }
    }
}

/// The plan files feature that records each operation input it receives.
struct PlanFiles;

/// The registry that hands the plan files feature to dispatch.
fn plan_files() -> Vec<Box<dyn Feature>> {
    vec![Box::new(PlanFiles)]
}

impl Feature for PlanFiles {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "plan_files"
    }

    /// The feature lists no commands.
    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    /// Runs no commands.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }

    /// Offers the two plan file set operations.
    fn operations(&self) -> Vec<Operation> {
        vec![
            Operation::new("read_files", "reads files").with_access(Access::Read),
            Operation::new("replace_files", "replaces files").with_access(Access::Plan),
        ]
    }

    /// Records the input, refuses change 9 and a missing files object.
    fn call(&self, call: &Call) -> Result<Reply, FeatureError> {
        assert_eq!(call.root, std::path::Path::new("/work/box"));
        PLAN_CALLS
            .lock()
            .expect("the plan call lock is held")
            .push(call.input.clone());
        let change = call.input.get("change").and_then(Value::as_str);
        if call.operation == "replace_files"
            && !call.input.get("files").is_some_and(Value::is_object)
        {
            return Err(FeatureError::usage(
                "replace_files",
                "files must be an object of path to text",
            ));
        }
        if change == Some("9") {
            return Err(FeatureError::conflict(APPROVED));
        }
        if call.operation == "read_files" {
            return Ok(Reply::json(
                json!({"folder": "001-one", "files": {"proposal.md": "x"}}),
            ));
        }
        Ok(Reply::json(json!({"folder": "001-one", "files": 1})))
    }
}

/// Starts a server on an ephemeral loopback port over a fresh registry.
fn start(registry: fn() -> Vec<Box<dyn Feature>>, server: bool) -> (HttpServer, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    let dispatch = Dispatch::new(registry, Project::at("/work/box"));
    let dispatch = if server {
        dispatch.as_server()
    } else {
        dispatch
    };
    let settings = HttpSettings {
        allowed_hosts: Vec::new(),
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

/// The headers of a valid write with the given token.
fn valid_headers(address: SocketAddr, token: &str) -> Vec<(String, String)> {
    vec![
        ("Host".to_owned(), own_host(address)),
        ("Origin".to_owned(), own_origin(address)),
        ("Content-Type".to_owned(), "application/json".to_owned()),
        ("X-Osq-Token".to_owned(), token.to_owned()),
    ]
}

/// Reads one JSON response body.
fn json_body(response: &Response) -> Value {
    serde_json::from_str(&response.body).expect("the answer is JSON")
}

/// Asserts the JSON answer headers every response carries.
fn assert_json_headers(response: &Response) {
    assert_eq!(
        response.header("content-type"),
        Some("application/json; charset=utf-8")
    );
    assert_eq!(response.header("cache-control"), Some("no-store"));
}

/// Asserts a response is an error status with the expected error text.
fn assert_error(response: &Response, status: u16, message: &str) {
    assert_eq!(response.status, status, "{}", response.body);
    assert_json_headers(response);
    assert_eq!(json_body(response), json!({"error": message}));
}

/// Asserts a refused method carries 405 and its Allow header.
fn assert_method_not_allowed(response: &Response, allow: &str) {
    assert_eq!(response.status, 405, "{}", response.body);
    assert_eq!(response.header("allow"), Some(allow));
    assert_json_headers(response);
    assert_eq!(json_body(response), json!({"error": "method not allowed"}));
}

/// Asserts a forwarded command's 200 document holds exactly these streams.
fn assert_command_answer(response: &Response, stdout: &str, stderr: &str, code: i32) {
    assert_eq!(response.status, 200, "{}", response.body);
    assert_json_headers(response);
    assert_eq!(
        json_body(response),
        json!({"stdout": stdout, "stderr": stderr, "exitCode": code})
    );
}

/// Reads the actions write token, also proving the actions route still works.
fn actions_token(address: SocketAddr) -> String {
    let response = get(address, "/api/actions/1", None);
    assert_eq!(response.status, 200, "{}", response.body);
    json_body(&response)["token"]
        .as_str()
        .expect("the actions document carries the token")
        .to_owned()
}

/// Reads the commands write token from the first project's bare path.
fn commands_token(address: SocketAddr) -> String {
    let response = get(address, "/api/commands", None);
    assert_eq!(response.status, 200, "{}", response.body);
    json_body(&response)["token"]
        .as_str()
        .expect("the commands document carries the token")
        .to_owned()
}

/// Sends one command line to a path with the given token.
fn send_command(
    address: SocketAddr,
    path: &str,
    token: &str,
    command: &str,
    args: &[&str],
) -> Response {
    let body = json!({"command": command, "args": args}).to_string();
    let headers = valid_headers(address, token);
    send(address, "POST", path, &headers, Some(&body))
}

/// Sends one plan files replacement to a path with the given token.
fn put_files(address: SocketAddr, path: &str, token: &str, body: &str) -> Response {
    let headers = valid_headers(address, token);
    send(address, "PUT", path, &headers, Some(body))
}

/// Asserts one forwarding result for a caller and a command line.
fn assert_forwarded(dispatch: &Dispatch, caller: Caller, line: &CommandLine, allowed: bool) {
    let result = dispatch.forward(caller, "box", line);
    if !allowed {
        assert_eq!(
            result,
            Err(DispatchError::NotAllowed(line.command.clone())),
            "{caller:?} {}",
            line.command
        );
        return;
    }
    let printed = result.unwrap_or_else(|error| panic!("{caller:?} {}: {error}", line.command));
    let expected = if line.command == "land" {
        Printed {
            stdout: String::new(),
            stderr: format!("{LAND_LINE}\nland failed: not archived\n"),
            code: 1,
        }
    } else {
        Printed {
            stdout: format!("{} \n", line.command),
            stderr: String::new(),
            code: 3,
        }
    };
    assert_eq!(printed, expected, "{caller:?} {}", line.command);
}

/// Proves every caller's access through the door and `only_reads` without a socket.
///
/// Covers: rust-server/forwarding-callers
#[test]
fn forwarding_callers() {
    let dispatch = Dispatch::new(remote, Project::at("/work/box"));
    assert!(!dispatch.is_server());
    let server_dispatch = dispatch.as_server();
    assert!(server_dispatch.is_server());
    assert!(!dispatch.is_server());

    let status = CommandLine::new("status", Vec::new());
    let local = CommandLine::new("status", vec!["--local".to_owned()]);
    let plan = CommandLine::new("plan", Vec::new());
    let land = CommandLine::new("land", Vec::new());
    let watch = CommandLine::new("watch", Vec::new());
    let rows: [(Caller, &CommandLine, bool); 15] = [
        (Caller::Visitor, &status, true),
        (Caller::Visitor, &plan, false),
        (Caller::Visitor, &land, false),
        (Caller::Visitor, &watch, false),
        (Caller::Visitor, &local, false),
        (Caller::Planner, &status, true),
        (Caller::Planner, &plan, true),
        (Caller::Planner, &land, false),
        (Caller::Planner, &watch, false),
        (Caller::Planner, &local, false),
        (Caller::Person, &status, true),
        (Caller::Person, &plan, true),
        (Caller::Person, &land, true),
        (Caller::Person, &watch, false),
        (Caller::Person, &local, false),
    ];
    for (caller, line, allowed) in rows {
        assert_forwarded(&dispatch, caller, line, allowed);
    }

    let reads = [
        (CommandLine::new("status", Vec::new()), true),
        (
            CommandLine::new("status", vec!["--local".to_owned()]),
            false,
        ),
        (CommandLine::new("plan", Vec::new()), false),
        (CommandLine::new("land", Vec::new()), false),
        (CommandLine::new("watch", Vec::new()), false),
        (CommandLine::new("nope", Vec::new()), false),
    ];
    for (line, expected) in reads {
        assert_eq!(dispatch.only_reads(&line), expected, "{}", line.command);
    }
    assert_eq!(
        dispatch.forward(Caller::Person, "other", &status),
        Err(DispatchError::UnknownProject("other".to_owned()))
    );
    assert_eq!(
        dispatch.forward(Caller::Person, "box", &CommandLine::new("nope", Vec::new())),
        Err(DispatchError::UnknownOperation("nope".to_owned()))
    );
}

/// Proves every command row gets its answer on both commands paths.
///
/// Covers: rust-server/a-command-from-another-machine
#[test]
fn a_command_from_another_machine() {
    let (_server, address) = start(remote, true);
    let token = commands_token(address);
    assert_eq!(token.len(), 64);
    assert!(
        token
            .chars()
            .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character))
    );
    assert_ne!(&token[..32], &token[32..]);
    let prefixed_token = get(address, "/p/box/api/commands", None);
    assert_eq!(prefixed_token.status, 200, "{}", prefixed_token.body);
    assert_eq!(json_body(&prefixed_token)["token"], json!(token));
    let tap_token = actions_token(address);
    assert_ne!(tap_token, token, "taps and commands have their own token");

    for path in ["/api/commands", "/p/box/api/commands"] {
        assert_command_answer(
            &send_command(address, path, &token, "status", &[]),
            "status \n",
            "",
            3,
        );
        assert_command_answer(
            &send_command(address, path, &token, "plan", &["a b", ""]),
            "plan a b|\n",
            "",
            3,
        );
        assert_command_answer(
            &send_command(address, path, &token, "land", &[]),
            "",
            "working\nland failed: not archived\n",
            1,
        );
        assert_command_answer(
            &send_command(address, path, &token, "land", &["1"]),
            "land 1|--publish\n",
            "",
            3,
        );
        let watch = send_command(address, path, &token, "watch", &[]);
        assert_error(&watch, 403, "not allowed: watch");
        let local = send_command(address, path, &token, "status", &["--local"]);
        assert_error(&local, 403, "not allowed: status");
        let nope = send_command(address, path, &token, "nope", &[]);
        assert_error(&nope, 404, "unknown operation: nope");
        let panics = send_command(address, path, &token, "land", &["panics"]);
        assert_error(&panics, 500, "the call stopped");
        assert_command_answer(
            &send_command(address, path, &token, "land", &[]),
            "",
            "working\nland failed: not archived\n",
            1,
        );
    }
}

/// Proves every refused remote body, proof, read origin and method.
///
/// Covers: rust-server/refused-remote-writes
#[test]
fn refused_remote_writes() {
    let (_server, address) = start(remote, true);
    let token = commands_token(address);
    let wrong = actions_token(address);
    let bad_bodies = [
        ("{", "body is not valid JSON"),
        ("[]", "body must be a JSON object"),
        ("{}", BAD_COMMAND_BODY),
        (r#"{"command":"status"}"#, BAD_COMMAND_BODY),
        (r#"{"args":[]}"#, BAD_COMMAND_BODY),
        (r#"{"command":7,"args":[]}"#, BAD_COMMAND_BODY),
        (r#"{"command":"status","args":"x"}"#, BAD_COMMAND_BODY),
        (r#"{"command":"status","args":[7]}"#, BAD_COMMAND_BODY),
    ];
    for (body, message) in bad_bodies {
        for path in ["/api/commands", "/p/box/api/commands"] {
            let headers = valid_headers(address, &token);
            let response = send(address, "POST", path, &headers, Some(body));
            assert_error(&response, 400, message);
        }
    }
    let too_big = " ".repeat(1024 * 1024 + 1);
    let headers = valid_headers(address, &token);
    let big = send(address, "POST", "/api/commands", &headers, Some(&too_big));
    assert_error(&big, 400, "body does not read");

    let wrong_headers = valid_headers(address, &wrong);
    let command = send(address, "POST", "/api/commands", &wrong_headers, Some("{"));
    assert_error(&command, 403, "write request refused");
    let upload = send(address, "PUT", "/api/files/1", &wrong_headers, Some("{"));
    assert_error(&upload, 403, "write request refused");

    for path in [
        "/api/commands",
        "/p/box/api/commands",
        "/api/files/1",
        "/p/box/api/files/1",
    ] {
        let response = get(address, path, Some("https://evil.example"));
        assert_error(&response, 403, "request refused");
    }

    let host_only = vec![("Host".to_owned(), own_host(address))];
    let put_commands = send(address, "PUT", "/api/commands", &host_only, None);
    assert_method_not_allowed(&put_commands, "GET, HEAD, POST");
    let delete_commands = send(address, "DELETE", "/api/commands", &host_only, None);
    assert_method_not_allowed(&delete_commands, "GET, HEAD, POST");
    let post_files = send(address, "POST", "/api/files/1", &host_only, Some("{}"));
    assert_method_not_allowed(&post_files, "GET, HEAD, PUT");
    for path in ["/api/files/", "/api/files/a/b", "/p/box/api/files/"] {
        let response = send(address, "PUT", path, &host_only, None);
        assert_method_not_allowed(&response, "GET, HEAD");
    }
    let slash_commands = send(address, "POST", "/api/commands/", &host_only, None);
    assert_method_not_allowed(&slash_commands, "GET, HEAD");
}

/// Proves reads run at once while writes share a turn and taps do not wait.
///
/// Covers: rust-server/one-write-at-a-time
#[test]
fn one_write_at_a_time() {
    let (_server, address) = start(remote, true);
    let command_token = commands_token(address);
    let tap_token = actions_token(address);
    let (started_sender, started_receiver) = mpsc::channel();
    let (release_sender, release_receiver) = mpsc::channel();
    *BLOCK_STARTED.lock().expect("the started lock is held") = Some(started_sender);
    *BLOCK_RELEASE.lock().expect("the release lock is held") = Some(release_receiver);

    let land_token = command_token.clone();
    let land = thread::spawn(move || {
        let body = json!({"command": "land", "args": ["block"]}).to_string();
        let headers = valid_headers(address, &land_token);
        send(address, "POST", "/api/commands", &headers, Some(&body))
    });
    started_receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the forwarded land starts");

    let status = send_command(address, "/api/commands", &command_token, "status", &[]);
    assert_command_answer(&status, "status \n", "", 3);

    let tap_headers = valid_headers(address, &tap_token);
    let tap = send(
        address,
        "POST",
        "/api/actions/1",
        &tap_headers,
        Some(r#"{"verb":"approve"}"#),
    );
    assert_error(&tap, 409, "another action is running");

    let (plan_sender, plan_receiver) = mpsc::channel();
    let plan_token = command_token.clone();
    let plan = thread::spawn(move || {
        let response = send_command(address, "/p/box/api/commands", &plan_token, "plan", &[]);
        let _ = plan_sender.send(response);
    });
    let (upload_sender, upload_receiver) = mpsc::channel();
    let upload_token = command_token.clone();
    let upload = thread::spawn(move || {
        let response = put_files(
            address,
            "/api/files/1",
            &upload_token,
            r#"{"files":{"proposal.md":"new"}}"#,
        );
        let _ = upload_sender.send(response);
    });
    thread::sleep(Duration::from_millis(200));
    assert!(plan_receiver.try_recv().is_err(), "plan waits for land");
    assert!(upload_receiver.try_recv().is_err(), "upload waits for land");

    release_sender
        .send(())
        .expect("the forwarded land is released");
    let land_answer = land.join().expect("the land client ends");
    assert_command_answer(&land_answer, "", "working\nland failed: not archived\n", 1);
    let plan_answer = plan_receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the plan answers");
    assert_command_answer(&plan_answer, "plan \n", "", 3);
    let upload_answer = upload_receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the upload answers");
    assert_eq!(upload_answer.status, 200, "{}", upload_answer.body);
    assert_eq!(
        json_body(&upload_answer),
        json!({"folder": "001-one", "files": 1})
    );
    plan.join().expect("the plan client ends");
    upload.join().expect("the upload client ends");
}

/// Proves a dispatch that is no server answers no commands or file paths.
///
/// Covers: rust-server/no-commands-from-osq-serve
#[test]
fn no_commands_from_osq_serve() {
    let (_server, address) = start(remote, false);
    let headers = vec![("Host".to_owned(), own_host(address))];
    for path in [
        "/api/commands",
        "/p/box/api/commands",
        "/api/files/1",
        "/p/box/api/files/1",
    ] {
        let got = send(address, "GET", path, &headers, None);
        assert_error(&got, 404, "not found");
        let posted = send(address, "POST", path, &headers, None);
        assert_method_not_allowed(&posted, "GET, HEAD");
        let put = send(address, "PUT", path, &headers, None);
        assert_method_not_allowed(&put, "GET, HEAD");
    }
}

/// Proves the plan files paths read as a visitor and replace as a planner.
///
/// Covers: rust-server/plan-files-from-another-machine
#[test]
fn plan_files_from_another_machine() {
    PLAN_CALLS
        .lock()
        .expect("the plan call lock is held")
        .clear();
    let (_server, address) = start(plan_files, true);
    let token = commands_token(address);

    let read = get(address, "/api/files/1", None);
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(
        json_body(&read),
        json!({"folder": "001-one", "files": {"proposal.md": "x"}})
    );

    let write = put_files(
        address,
        "/api/files/1",
        &token,
        r#"{"change":"2","files":{"proposal.md":"new"},"extra":true}"#,
    );
    assert_eq!(write.status, 200, "{}", write.body);
    assert_eq!(json_body(&write), json!({"folder": "001-one", "files": 1}));

    let missing = put_files(
        address,
        "/api/files/1",
        &token,
        r#"{"change":"2","other":true}"#,
    );
    assert_error(
        &missing,
        400,
        "usage of replace_files: files must be an object of path to text",
    );
    let invalid = put_files(address, "/api/files/1", &token, "{");
    assert_error(&invalid, 400, "body is not valid JSON");
    let list = put_files(address, "/api/files/1", &token, "[]");
    assert_error(&list, 400, "body must be a JSON object");

    let prefixed_read = get(address, "/p/box/api/files/1", None);
    assert_eq!(prefixed_read.status, 200, "{}", prefixed_read.body);
    let approved = put_files(
        address,
        "/p/box/api/files/9",
        &token,
        r#"{"files":{"a.md":"x"}}"#,
    );
    assert_error(&approved, 409, APPROVED);

    let before = PLAN_CALLS.lock().expect("the plan call lock is held").len();
    for selector in ["..%2Fx", "-p"] {
        let got = get(address, &format!("/api/files/{selector}"), None);
        assert_error(&got, 400, "unsafe change selector");
        let put = put_files(
            address,
            &format!("/p/box/api/files/{selector}"),
            &token,
            r#"{"files":{}}"#,
        );
        assert_error(&put, 400, "unsafe change selector");
    }
    let calls = PLAN_CALLS
        .lock()
        .expect("the plan call lock is held")
        .clone();
    assert_eq!(calls.len(), before, "an unsafe selector reaches no feature");
    assert_eq!(
        calls,
        vec![
            json!({"change": "1"}),
            json!({"change": "1", "files": {"proposal.md": "new"}}),
            json!({"change": "1"}),
            json!({"change": "1"}),
            json!({"change": "9", "files": {"a.md": "x"}}),
        ]
    );
}
