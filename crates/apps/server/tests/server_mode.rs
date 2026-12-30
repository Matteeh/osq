//! Proves the server document, the server's published land and a server that
//! ends between commands, without a child process.

mod client;

use std::fs;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use osq_core::{Access, Command, Feature, FeatureError, Invocation, Output};
use osq_kernel_storage::watch_state_dir;
use osq_server::{
    Action, Caller, CommandLine, Dashboard, Dispatch, HttpServer, HttpSettings, Project,
};
use serde_json::{Value, json};

use client::Response;

/// How long a test waits for a channel or an exit.
const WAIT: Duration = Duration::from_secs(5);

/// Sends once when the slow command starts.
static SLOW_STARTED: Mutex<Option<mpsc::Sender<()>>> = Mutex::new(None);
/// Releases the slow command; a timeout lets it end on its own.
static SLOW_RELEASE: Mutex<Option<mpsc::Receiver<()>>> = Mutex::new(None);

/// A feature with no operations or commands.
struct Empty;

/// The registry that offers no feature work.
fn empty_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(Empty)]
}

impl Feature for Empty {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "empty"
    }

    /// The feature lists no commands.
    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    /// The feature runs no commands.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }
}

/// A feature that prints the command and arguments it receives.
struct Commands;

/// The registry that offers the printing feature.
fn commands_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(Commands)]
}

impl Feature for Commands {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "commands"
    }

    /// The commands the land and tap tests use.
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new("land", "lands", "<id>").with_access(Access::Human),
            Command::new("retry", "retries", "<id> <target>").with_access(Access::Human),
            Command::new("status", "prints status", "").with_access(Access::Human),
        ]
    }

    /// Prints the command name and its arguments separated by spaces.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let mut text = invocation.command.clone();
        for argument in &invocation.args {
            text.push(' ');
            text.push_str(argument);
        }
        text.push('\n');
        Ok(Output::text(text))
    }
}

/// A feature whose `slow` command waits until the test releases it.
struct Slow;

/// The registry that offers the slow feature.
fn slow_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(Slow)]
}

impl Feature for Slow {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "slow"
    }

    /// The one slow command the end test forwards.
    fn commands(&self) -> Vec<Command> {
        vec![Command::new("slow", "waits", "").with_access(Access::Human)]
    }

    /// Signals its start, waits for release, then prints its name.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        if invocation.command == "slow" {
            if let Some(sender) = SLOW_STARTED
                .lock()
                .expect("the started lock is held")
                .take()
            {
                let _ = sender.send(());
            }
            if let Some(receiver) = SLOW_RELEASE
                .lock()
                .expect("the release lock is held")
                .take()
            {
                let _ = receiver.recv_timeout(WAIT);
            }
        }
        Ok(Output::text(format!("{}\n", invocation.command)))
    }
}

/// Creates a scratch project root named `box` and a scratch home.
fn scratch(name: &str) -> (PathBuf, PathBuf) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("server_mode")
        .join(name);
    let _ = fs::remove_dir_all(&base);
    let root = base.join("box");
    let home = base.join("home");
    fs::create_dir_all(&root).expect("the project root is created");
    fs::create_dir_all(&home).expect("the home is created");
    (root, home)
}

/// Writes one watch record file, creating its folder.
fn write_record(dir: &Path, file: &str, text: &str) {
    fs::create_dir_all(dir).expect("the watch state folder is created");
    fs::write(dir.join(file), text).expect("the record is written");
}

/// Starts a server on an ephemeral loopback port.
fn start(dispatch: Dispatch) -> (HttpServer, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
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

/// Sends a GET with the server's own Host.
fn get(address: SocketAddr, path: &str) -> Response {
    let host = own_host(address);
    client::request(address, "GET", path, &[("Host", &host)])
}

/// Sends a POST command line with a valid write proof.
fn post_command(address: SocketAddr, token: &str, body: &str) -> Response {
    let host = own_host(address);
    let origin = own_origin(address);
    let text = format!(
        "POST /api/commands HTTP/1.1\r\nHost: {host}\r\nOrigin: {origin}\r\nContent-Type: application/json\r\nX-Osq-Token: {token}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    client::send(address, &text)
}

/// Reads one JSON response body.
fn json_body(response: &Response) -> Value {
    assert_eq!(
        response.header("content-type"),
        Some("application/json; charset=utf-8")
    );
    assert_eq!(response.header("cache-control"), Some("no-store"));
    serde_json::from_str(&response.body).expect("the answer is JSON")
}

/// Asserts both server document paths answer one project's expected document.
fn assert_document(address: SocketAddr, expected: &Value) {
    for path in ["/api/server", "/p/box/api/server"] {
        let response = get(address, path);
        assert_eq!(response.status, 200, "{path}");
        assert_eq!(json_body(&response), *expected, "{path}");
    }
}

/// Proves both server document paths answer only a named dispatch, freshly.
///
/// Covers: rust-server/what-a-server-says-about-itself
#[test]
fn what_a_server_says_about_itself() {
    let (root, home) = scratch("document");
    let unnamed = Dispatch::new(empty_registry, Project::at(&root));
    assert!(unnamed.server_document("box").is_none());
    let (_server, address) = start(unnamed);
    for path in ["/api/server", "/p/box/api/server"] {
        let response = get(address, path);
        assert_eq!(response.status, 404, "{path}");
        assert_eq!(json_body(&response), json!({"error": "not found"}));
    }

    let named = Dispatch::new(empty_registry, Project::at(&root)).named("Box one", &home);
    assert!(named.server_document("other").is_none());
    let (root, home) = scratch("document_named");
    let named = Dispatch::new(empty_registry, Project::at(&root)).named("Box one", &home);
    let (_server, address) = start(named);
    let dir = watch_state_dir(&root, &home);
    let log = dir.join("watch.log").to_string_lossy().into_owned();
    let no_records = json!({
        "name": "Box one",
        "project": "box",
        "path": "/p/box/",
        "service": null,
        "watcher": null,
        "log": log,
    });
    assert_document(address, &no_records);

    let pid = std::process::id();
    write_record(
        &dir,
        "service.json",
        &format!(r#"{{"pid":{pid},"startedAt":"s","log":"l"}}"#),
    );
    write_record(
        &dir,
        "watcher.json",
        &format!(
            r#"{{"pid":{pid},"mode":"background","version":"0.3.0","commit":"abc1234","startedAt":"s","waiting":"osq build is stale"}}"#
        ),
    );
    let with_records = json!({
        "name": "Box one",
        "project": "box",
        "path": "/p/box/",
        "service": {"pid": pid, "startedAt": "s", "log": "l"},
        "watcher": {
            "pid": pid,
            "mode": "background",
            "version": "0.3.0",
            "commit": "abc1234",
            "startedAt": "s",
            "waiting": "osq build is stale",
        },
        "log": log,
    });
    assert_document(address, &with_records);

    fs::remove_file(dir.join("service.json")).expect("the service record is removed");
    write_record(
        &dir,
        "watcher.json",
        &format!(
            r#"{{"pid":{pid},"mode":"terminal","version":"0.3.0","commit":"abc1234","startedAt":"s","waiting":"waiting for a person"}}"#
        ),
    );
    let terminal = json!({
        "name": "Box one",
        "project": "box",
        "path": "/p/box/",
        "service": null,
        "watcher": {
            "pid": pid,
            "mode": "terminal",
            "version": "0.3.0",
            "commit": "abc1234",
            "startedAt": "s",
            "waiting": "waiting for a person",
        },
        "log": log,
    });
    assert_document(address, &terminal);
}

/// Proves only a server dispatch adds `--publish` to its two lands.
///
/// Covers: rust-server/a-server-s-land-publishes
#[test]
fn a_server_s_land_publishes() {
    let plain = Dispatch::new(commands_registry, Project::at("/work/box"));
    let server = plain.as_server();
    let land = Action::Land;
    let retry = Action::Retry {
        target: "2".to_owned(),
    };
    let landed = |dispatch: &Dispatch, action: &Action| {
        dispatch
            .act(Caller::Person, "box", "1", action)
            .expect("the tap runs")
            .stdout
    };
    assert_eq!(landed(&plain, &land), "land 1\n");
    assert_eq!(landed(&server, &land), "land 1 --publish\n");
    assert_eq!(landed(&plain, &retry), "retry 1 2\n");
    assert_eq!(landed(&server, &retry), "retry 1 2\n");

    let land_line = CommandLine::new("land", vec!["1".to_owned()]);
    let forwarded = |dispatch: &Dispatch, line: &CommandLine| {
        dispatch
            .forward(Caller::Person, "box", line)
            .expect("the command runs")
            .stdout
    };
    assert_eq!(forwarded(&plain, &land_line), "land 1\n");
    assert_eq!(forwarded(&server, &land_line), "land 1 --publish\n");
    let status = CommandLine::new("status", vec!["1".to_owned()]);
    assert_eq!(forwarded(&plain, &status), "status 1\n");
    assert_eq!(forwarded(&server, &status), "status 1\n");
}

/// Waits until connections to an ended server are refused.
fn waits_until_nothing_answers(address: SocketAddr) {
    let deadline = Instant::now() + WAIT;
    loop {
        if TcpStream::connect_timeout(&address, Duration::from_millis(100)).is_err() {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the server still answers after it ended"
        );
        thread::sleep(Duration::from_millis(20));
    }
}

/// Proves `run_until` waits for a running command, then gives its answer time.
///
/// Covers: rust-server/a-server-ends-between-commands
#[test]
fn a_server_ends_between_commands() {
    let dispatch = Dispatch::new(slow_registry, Project::at("/work/box")).as_server();
    let (server, address) = start(dispatch);
    let token_response = get(address, "/api/commands");
    assert_eq!(token_response.status, 200, "{}", token_response.body);
    let token = json_body(&token_response)["token"]
        .as_str()
        .expect("the commands document carries a token")
        .to_owned();

    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    *SLOW_STARTED.lock().expect("the started lock is held") = Some(started_tx);
    *SLOW_RELEASE.lock().expect("the release lock is held") = Some(release_rx);
    let body = json!({"command": "slow", "args": []}).to_string();
    let client_token = token.clone();
    let command = thread::spawn(move || post_command(address, &client_token, &body));
    started_rx
        .recv_timeout(WAIT)
        .expect("the slow command starts");

    let (ready_tx, ready_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let ended = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&ended);
    let serving = thread::spawn(move || {
        server.run_until(
            || {
                let _ = ready_tx.send(());
            },
            || flag.load(Ordering::SeqCst),
        );
        let _ = done_tx.send(());
    });
    ready_rx
        .recv_timeout(WAIT)
        .expect("the server start to run");

    ended.store(true, Ordering::SeqCst);
    thread::sleep(Duration::from_millis(1200));
    assert!(
        done_rx.try_recv().is_err(),
        "the server waited for the running command"
    );
    release_tx.send(()).expect("the slow command is released");
    let answer = command.join().expect("the command client ends");
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert_eq!(
        json_body(&answer),
        json!({"stdout": "slow\n", "stderr": "", "exitCode": 0})
    );
    done_rx
        .recv_timeout(WAIT)
        .expect("the server ends after the grace period");
    serving.join().expect("the server thread ends");
    waits_until_nothing_answers(address);
}
