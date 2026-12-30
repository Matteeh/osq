//! Proves the remote client against a small server with prepared answers.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use osq_core::{Access, Command, Printed};
use osq_kernel_remote::{Server, run};
use osq_kernel_storage::read_plan_files;
use serde_json::{Value, json};

/// The project name the small servers serve.
const PROJECT: &str = "osq";
/// The server folder path a plan handoff line holds in the tests.
const SERVER_CHANGES: &str = "/work/box/openspec/changes/";
/// The marker between a plan handoff's change folder and its next step.
const HANDOFF_NEXT: &str = " \u{2014} next: ";

/// One prepared HTTP answer.
#[derive(Clone)]
struct Reply {
    /// The status code.
    status: u16,
    /// The response body text.
    body: String,
}

/// One request the small server received.
#[derive(Clone, Debug)]
struct Got {
    /// The request method.
    method: String,
    /// The request path with its query.
    path: String,
    /// The request headers with their names lowercased.
    headers: Vec<(String, String)>,
    /// The request body text.
    body: String,
}

impl Got {
    /// The first value of a header, ignoring case.
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// A loopback server that answers prepared replies in order and keeps every
/// request it got.
struct SmallServer {
    /// The loopback address the server listens on.
    address: SocketAddr,
    /// Every request received so far.
    got: Arc<Mutex<Vec<Got>>>,
    /// Tells the accept loop to stop.
    stop: Arc<AtomicBool>,
    /// The accept loop's join handle.
    thread: Option<JoinHandle<()>>,
}

impl SmallServer {
    /// Starts the server with the replies it gives in order.
    fn start(replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("the small server binds");
        listener
            .set_nonblocking(true)
            .expect("the listener becomes nonblocking");
        let address = listener.local_addr().expect("the listener has an address");
        let got = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let thread_got = Arc::clone(&got);
        let thread_stop = Arc::clone(&stop);
        let thread = thread::spawn(move || {
            let mut replies = replies.into_iter();
            while !thread_stop.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        serve(stream, &mut replies, &thread_got);
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(2));
                    }
                    Err(error) => panic!("the small server accept failed: {error}"),
                }
            }
        });
        Self {
            address,
            got,
            stop,
            thread: Some(thread),
        }
    }

    /// The project URL with its trailing slash.
    fn base(&self) -> String {
        format!("http://{}/p/{PROJECT}/", self.address)
    }

    /// The server value read from this server's base URL.
    fn server(&self) -> Server {
        Server::read(&self.base())
            .expect("the test URL is valid")
            .expect("a server is read")
    }

    /// The requests received so far, in order.
    fn requests(&self) -> Vec<Got> {
        self.got.lock().expect("the request lock is held").clone()
    }
}

impl Drop for SmallServer {
    /// Stops the accept loop and waits for it.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Answers one connection from the next prepared reply and records the request.
fn serve(
    mut stream: TcpStream,
    replies: &mut impl Iterator<Item = Reply>,
    got: &Arc<Mutex<Vec<Got>>>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let request = read_request(&mut stream);
    got.lock().expect("the request lock is held").push(request);
    let reply = replies.next().unwrap_or(Reply {
        status: 500,
        body: "{\"error\":\"no prepared answer\"}".to_owned(),
    });
    let text = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        reply.status,
        reason(reply.status),
        reply.body.len(),
        reply.body
    );
    let _ = stream.write_all(text.as_bytes());
    let _ = stream.flush();
}

/// Reads one HTTP request's head and body.
fn read_request(stream: &mut TcpStream) -> Got {
    let mut buffer = Vec::new();
    let mut piece = [0_u8; 1024];
    let head_end = loop {
        let count = stream.read(&mut piece).expect("the request reads");
        assert!(count > 0, "the request head is present");
        buffer.extend_from_slice(&piece[..count]);
        if let Some(at) = find_bytes(&buffer, b"\r\n\r\n") {
            break at;
        }
    };
    let head = String::from_utf8_lossy(&buffer[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next().expect("the request has a line").split(' ');
    let method = first.next().expect("the request has a method").to_owned();
    let path = first.next().expect("the request has a path").to_owned();
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    let length = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .unwrap_or(0);
    let body_start = head_end + 4;
    while buffer.len() < body_start + length {
        let count = stream.read(&mut piece).expect("the body reads");
        assert!(count > 0, "the request body is present");
        buffer.extend_from_slice(&piece[..count]);
    }
    let body = String::from_utf8_lossy(&buffer[body_start..body_start + length]).into_owned();
    Got {
        method,
        path,
        headers,
        body,
    }
}

/// Finds `needle` in `haystack`.
fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// The status line's reason phrase.
fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        403 => "Forbidden",
        409 => "Conflict",
        502 => "Bad Gateway",
        _ => "Error",
    }
}

/// A 200 reply with `body`.
fn ok(body: impl Into<String>) -> Reply {
    Reply {
        status: 200,
        body: body.into(),
    }
}

/// A reply with `status` and `body`.
fn status(status: u16, body: impl Into<String>) -> Reply {
    Reply {
        status,
        body: body.into(),
    }
}

/// A command result reply for the given streams and code.
fn result_reply(stdout: &str, stderr: &str, code: i32) -> Reply {
    ok(json!({"stdout": stdout, "stderr": stderr, "exitCode": code}).to_string())
}

/// A fresh home folder for one test.
fn fresh_home(name: &str) -> PathBuf {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("remote")
        .join(name);
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).expect("the scratch home is created");
    home
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// A read command for the remote tests.
fn show() -> Command {
    Command::new("show", "shows", "").with_access(Access::Read)
}

/// A plan command for the remote tests.
fn plan() -> Command {
    Command::new("plan", "plans", "").with_access(Access::Plan)
}

/// A lint command for the remote tests.
fn lint() -> Command {
    Command::new("lint", "lints", "").with_access(Access::Plan)
}

/// A plan handoff text for `folder` under `prefix`.
fn handoff(prefix: &str, folder: &str) -> String {
    format!(
        "before\n{prefix}{folder}: ask your planning tool to plan change {folder}{HANDOFF_NEXT}unplanned \u{2014} osq plan 7\n\nPaste this into a new agent session to plan it:\n\nYou are the planner for osq change {folder}.\nRead {prefix}{folder}/plan-prompt.md and follow it exactly; it is your complete prompt.\n\nIn Claude Code, /osq-plan 7 does the same.\n"
    )
}

/// Proves every row of the `OSQ_SERVER` value table.
///
/// Covers: rust-remote/server-values
#[test]
fn server_values() {
    for value in ["", "  "] {
        assert_eq!(Server::read(value).expect("blank reads"), None, "{value:?}");
    }
    for value in [
        "https://box.example.ts.net/p/osq",
        " http://127.0.0.1:4174/p/osq-server/ ",
        "http://localhost:1/p/a_b.c",
    ] {
        assert!(
            Server::read(value).expect("valid reads").is_some(),
            "{value}"
        );
    }
    for value in [
        "box",
        "ftp://box/p/a",
        "https://box",
        "https://box/a",
        "https://box/p/",
        "https://box/p/a/b",
        "https://box/p/a?x=1",
        "https://box/p/a#x",
        "https://box/p/-a",
        "https://me:secret@box/p/a",
        "https:///p/a",
        "https://box@evil/p/a",
        "https://bo x/p/a",
        "https://box:bad/p/a",
        "https://a:b:c/p/a",
        "https://:80/p/a",
    ] {
        let error = Server::read(value).expect_err(value);
        assert_eq!(
            error.to_string(),
            format!("OSQ_SERVER must look like https://<host>/p/<project>/: {value}"),
            "{value}"
        );
    }
}

/// Proves a command reads the token and posts its arguments to the server.
///
/// Covers: rust-remote/a-command-on-the-server
#[test]
fn a_command_on_the_server() {
    let server = SmallServer::start(vec![ok(r#"{"token":"t0"}"#), result_reply("out", "err", 3)]);
    let home = fresh_home("command");
    let args = vec!["1".to_owned(), "--json".to_owned()];
    let printed = run(&server.server(), &home, &show(), &args).expect("the command runs");
    assert_eq!(
        printed,
        Printed {
            stdout: "out".to_owned(),
            stderr: "err".to_owned(),
            code: 3,
        }
    );
    let requests = server.requests();
    assert_eq!(requests.len(), 2, "one token read and one command post");
    assert_eq!(requests[0].method, "GET");
    assert_eq!(requests[0].path, "/p/osq/api/commands");
    assert_eq!(requests[1].method, "POST");
    assert_eq!(requests[1].path, "/p/osq/api/commands");
    let origin = format!("http://{}", server.address);
    assert_eq!(requests[1].header("origin"), Some(origin.as_str()));
    assert_eq!(requests[1].header("x-osq-token"), Some("t0"));
    assert_eq!(requests[1].header("content-type"), Some("application/json"));
    let body: Value = serde_json::from_str(&requests[1].body).expect("the body is JSON");
    assert_eq!(body, json!({"command": "show", "args": ["1", "--json"]}));
}

/// Proves a local command asks no server.
///
/// Covers: rust-remote/a-local-call
#[test]
fn a_local_call() {
    let server_handle = SmallServer::start(vec![ok(r#"{"token":"t0"}"#)]);
    let server = server_handle.server();
    let home = fresh_home("local");
    let watch = Command::new("watch", "watches", "").with_access(Access::Local);
    let watch_error = run(&server, &home, &watch, &["--worker".to_owned()])
        .expect_err("the local command is refused");
    assert_eq!(
        watch_error.to_string(),
        "osq watch runs only locally; unset OSQ_SERVER to run it here, or run it on the server"
    );
    let plan_command = Command::new("plan", "plans", "")
        .with_access(Access::Plan)
        .with_local_argument("--here");
    let plan_error = run(&server, &home, &plan_command, &["--here".to_owned()])
        .expect_err("the local argument is refused");
    assert_eq!(
        plan_error.to_string(),
        "osq plan --here runs only locally; unset OSQ_SERVER to run it here, or run it on the server"
    );
    assert!(
        server_handle.requests().is_empty(),
        "no connection is opened for a local call"
    );
}

/// Proves every bad or failed answer gives its error text.
///
/// Covers: rust-remote/answers-that-are-no-result
#[test]
fn answers_that_are_no_result() {
    let cases: Vec<(Vec<Reply>, String)> = vec![
        (
            vec![
                ok(r#"{"token":"t0"}"#),
                status(403, r#"{"error":"not allowed: x"}"#),
            ],
            "refused the request (403): not allowed: x".to_owned(),
        ),
        (
            vec![status(502, "<html>bad</html>")],
            "refused the request (502): Bad Gateway".to_owned(),
        ),
        (
            vec![ok("<html>")],
            "does not answer like an osq server that runs commands".to_owned(),
        ),
        (
            vec![ok("{}")],
            "does not answer like an osq server that runs commands".to_owned(),
        ),
        (
            vec![
                ok(r#"{"token":"t0"}"#),
                ok(r#"{"stdout":"out","stderr":"err"}"#),
            ],
            "does not answer like an osq server that runs commands".to_owned(),
        ),
        (
            vec![
                ok(r#"{"token":"t0"}"#),
                ok(r#"{"stdout":"out","stderr":"err","exitCode":"3"}"#),
            ],
            "does not answer like an osq server that runs commands".to_owned(),
        ),
    ];
    for (replies, suffix) in cases {
        let server = SmallServer::start(replies);
        let base = server.base();
        let error = run(&server.server(), &fresh_home("answers"), &show(), &[]);
        let error = error.expect_err("the answer is not a result");
        let expected = if suffix.starts_with("refused") {
            format!("the osq server at {base} {suffix}")
        } else {
            format!("{base} {suffix}")
        };
        assert_eq!(error.to_string(), expected);
    }
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    let address = listener.local_addr().expect("the listener has an address");
    drop(listener);
    let base = format!("http://{address}/p/{PROJECT}/");
    let server = Server::read(&base)
        .expect("the URL is valid")
        .expect("a server is read");
    let error = run(&server, &fresh_home("answers-down"), &show(), &[])
        .expect_err("nothing listens on the port");
    let text = error.to_string();
    let prefix = format!("could not reach the osq server at {base}: ");
    assert!(text.starts_with(&prefix), "{text}");
    assert!(text.len() > prefix.len(), "the reason is not empty");
}

/// Proves a plan handoff fetches the copy and rewrites its path.
///
/// Covers: rust-remote/a-plan-fetches-its-files
#[test]
fn a_plan_fetches_its_files() {
    let home = fresh_home("plan");
    let text = handoff(SERVER_CHANGES, "007-a");
    let files = json!({
        "folder": "007-a",
        "files": {"plan-prompt.md": "prompt", "proposal.md": "new"}
    })
    .to_string();
    let server = SmallServer::start(vec![
        ok(r#"{"token":"t0"}"#),
        result_reply(&text, "", 0),
        ok(files),
    ]);
    let server_value = server.server();
    let copy = home
        .join(".osq/remote")
        .join(format!("127.0.0.1-{}", server.address.port()))
        .join(PROJECT)
        .join("007-a");
    write(&copy.join("old.md"), "old");
    let printed = run(&server_value, &home, &plan(), &["7".to_owned()]).expect("the plan runs");
    let expected_files: BTreeMap<String, String> =
        [("plan-prompt.md", "prompt"), ("proposal.md", "new")]
            .iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
            .collect();
    assert_eq!(
        read_plan_files(&copy).expect("the copy reads"),
        expected_files
    );
    assert!(!copy.join("old.md").exists(), "an old file is removed");
    let copy_text = copy.display().to_string();
    let expected = format!(
        "before\n{copy_text}: ask your planning tool to plan change 007-a{HANDOFF_NEXT}unplanned \u{2014} osq plan 7\n\nPaste this into a new agent session to plan it:\n\nYou are the planner for osq change 007-a.\nRead {copy_text}/plan-prompt.md and follow it exactly; it is your complete prompt.\n"
    );
    assert_eq!(printed.stdout, expected);
    assert_eq!(printed.code, 0);
    let requests = server.requests();
    assert_eq!(requests.len(), 3, "token, command, files");
    assert_eq!(requests[2].path, "/p/osq/api/files/007-a");
}

/// Runs one `plan` and checks that its output is unchanged and no copy exists.
fn assert_plan_passes_through(args: &[&str], code: i32, folder: &str) {
    let home = fresh_home("plan-once");
    let text = handoff(SERVER_CHANGES, folder);
    let server = SmallServer::start(vec![ok(r#"{"token":"t0"}"#), result_reply(&text, "", code)]);
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let printed = run(&server.server(), &home, &plan(), &args).expect("the plan call ends");
    assert_eq!(printed.stdout, text, "{args:?}");
    assert_eq!(printed.code, code, "{args:?}");
    assert!(
        !home.join(".osq").exists(),
        "no working copy folder is written for {args:?}"
    );
}

/// Proves plans without a copy write nothing and bad files fail.
///
/// Covers: rust-remote/plans-without-a-copy
#[test]
fn plans_without_a_copy() {
    for (args, code, folder) in [
        (&["7", "-p"][..], 0, "007-a"),
        (&["7", "--print"][..], 0, "007-a"),
        (&["7", "--run"][..], 0, "007-a"),
        (&["7"][..], 1, "007-a"),
        (&["7"][..], 0, "../007-a"),
        (&["7"][..], 0, ".."),
        (&["7"][..], 0, "007-a/x"),
    ] {
        assert_plan_passes_through(args, code, folder);
    }
    let no_server_path = handoff("", "007-a").replace("before\n007-a: ask", "before\n: ask");
    let server = SmallServer::start(vec![
        ok(r#"{"token":"t0"}"#),
        result_reply(&no_server_path, "", 0),
    ]);
    let home = fresh_home("plan-empty-path");
    let printed = run(&server.server(), &home, &plan(), &["7".to_owned()])
        .expect("an empty server path gives no copy");
    assert_eq!(printed.stdout, no_server_path);
    assert!(!home.join(".osq").exists(), "no folder is written");
    let text = handoff(SERVER_CHANGES, "007-a");
    let cases: [(&str, &str); 3] = [
        (
            r#"{"folder":"007-a","files":{"../x":"bad"}}"#,
            "path outside the change folder: ../x",
        ),
        (
            r#"{"folder":"007-a","files":{"proposal.md":7}}"#,
            "does not answer like an osq server that runs commands",
        ),
        (
            r#"{"folder":"007-a","files":{}}"#,
            "the server gave no files for change 007-a",
        ),
    ];
    for (files, expected) in cases {
        let server = SmallServer::start(vec![
            ok(r#"{"token":"t0"}"#),
            result_reply(&text, "", 0),
            ok(files),
        ]);
        let base = server.base();
        let error = run(
            &server.server(),
            &fresh_home("plan-bad"),
            &plan(),
            &["7".to_owned()],
        );
        let error = error.expect_err("the plan copy fails");
        let expected = if expected.starts_with("does not answer") {
            format!("{base} {expected}")
        } else {
            expected.to_owned()
        };
        assert_eq!(error.to_string(), expected, "{files}");
    }
}

/// Writes the two working copies under `home` for a server on `port`.
fn lint_copies(home: &Path, port: u16) {
    let root = home
        .join(".osq/remote")
        .join(format!("127.0.0.1-{port}"))
        .join(PROJECT);
    write(&root.join("007-a/proposal.md"), "new");
    write(&root.join("007-a/tasks/1.md"), "task");
    write(&root.join("007-a/.run/manifest.json"), "manifest");
    write(&root.join("008-b/proposal.md"), "other");
}

/// Proves a lint uploads its copies and a refusal ends the call.
///
/// Covers: rust-remote/a-lint-sends-its-copies
#[test]
fn a_lint_sends_its_copies() {
    let home = fresh_home("lint");
    let server = SmallServer::start(vec![
        ok(r#"{"token":"t0"}"#),
        ok(r#"{"folder":"007-a","files":2}"#),
        ok(r#"{"token":"t1"}"#),
        result_reply("lint out", "", 0),
    ]);
    lint_copies(&home, server.address.port());
    let args = vec!["7".to_owned(), "--json".to_owned(), "9".to_owned()];
    let printed = run(&server.server(), &home, &lint(), &args).expect("the lint runs");
    assert_eq!(printed.stdout, "lint out");
    let requests = server.requests();
    assert_eq!(requests.len(), 4, "token, upload, token, command");
    assert_eq!(requests[1].method, "PUT");
    assert_eq!(requests[1].path, "/p/osq/api/files/007-a");
    let body: Value = serde_json::from_str(&requests[1].body).expect("the upload is JSON");
    assert_eq!(
        body,
        json!({"files": {"proposal.md": "new", "tasks/1.md": "task"}})
    );
    assert_eq!(requests[3].method, "POST");
    let line: Value = serde_json::from_str(&requests[3].body).expect("the command is JSON");
    assert_eq!(
        line,
        json!({"command": "lint", "args": ["7", "--json", "9"]})
    );

    let refused_home = fresh_home("lint-refused");
    let refused = SmallServer::start(vec![
        ok(r#"{"token":"t0"}"#),
        status(
            409,
            r#"{"error":"change 007-a is approved; only an unapproved change's files move"}"#,
        ),
    ]);
    lint_copies(&refused_home, refused.address.port());
    let base = refused.base();
    let error = run(&refused.server(), &refused_home, &lint(), &args)
        .expect_err("the refused upload ends the call");
    assert_eq!(
        error.to_string(),
        format!(
            "the osq server at {base} refused the request (409): change 007-a is approved; only an unapproved change's files move"
        )
    );
    let refused_requests = refused.requests();
    assert_eq!(refused_requests.len(), 2, "token then upload, no command");
    assert_eq!(refused_requests[1].method, "PUT");
}

/// Proves lint treats a missing work root as no copies and refuses a bad one.
///
/// Covers: rust-remote/a-lint-sends-its-copies
#[test]
fn lint_work_root_missing_or_unreadable() {
    let home = fresh_home("lint-missing-root");
    let server = SmallServer::start(vec![
        ok(r#"{"token":"t0"}"#),
        result_reply("lint out", "", 0),
    ]);
    let args = vec!["7".to_owned()];
    let printed = run(&server.server(), &home, &lint(), &args).expect("the lint runs");
    assert_eq!(printed.stdout, "lint out");
    assert_eq!(server.requests().len(), 2, "no upload is sent");

    let bad_home = fresh_home("lint-bad-root");
    let bad_server = SmallServer::start(vec![ok(r#"{"token":"t0"}"#)]);
    let root = bad_home
        .join(".osq/remote")
        .join(format!("127.0.0.1-{}", bad_server.address.port()))
        .join(PROJECT);
    write(&root, "not a folder");
    let error = run(&bad_server.server(), &bad_home, &lint(), &args)
        .expect_err("an unreadable work root is refused");
    let text = error.to_string();
    assert!(text.starts_with("cannot use "), "{text}");
    assert!(text.contains(&root.display().to_string()), "{text}");
}
