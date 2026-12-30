//! Proves the built binary runs a server from `server start` to `server stop`
//! and through a new build.

use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use osq_kernel_storage::watch_state_dir;
use serde_json::Value;

/// The path of the built binary under test.
const BINARY: &str = env!("CARGO_BIN_EXE_osq");

/// The project root's folder, which is its path segment.
const PROJECT: &str = "box";

/// The configured server name the document shows.
const SERVER_NAME: &str = "Test server";

/// How long a condition waits to hold.
const WAIT: Duration = Duration::from_secs(10);

/// A scratch project, home and copied program for one binary run.
struct Scratch {
    /// The project root.
    root: PathBuf,
    /// The private home folder.
    home: PathBuf,
    /// The copied binary both start and stop run from.
    program: PathBuf,
    /// The free loopback port the server uses.
    port: u16,
}

/// Runs `server stop` when the test ends, also after a failed assertion.
struct Guard<'a> {
    /// The scratch folder holding the paths to stop.
    scratch: &'a Scratch,
}

impl Guard<'_> {
    /// Runs `server stop` and gives its output.
    fn stop(&self) -> Output {
        run_binary(self.scratch, &["server", "stop"])
    }
}

impl Drop for Guard<'_> {
    /// Runs `server stop` as the test's last act.
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

/// Makes a fresh scratch project, home and executable copy of the binary.
fn scratch(name: &str) -> Scratch {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("server_cli")
        .join(name);
    let _ = fs::remove_dir_all(&base);
    let root = base.join(PROJECT);
    let home = base.join("home");
    let program = base.join("bin").join("osq");
    fs::create_dir_all(root.join("openspec").join("changes"))
        .expect("the project's changes folder is created");
    fs::create_dir_all(home.join(".osq")).expect("the home folder is created");
    fs::create_dir_all(program.parent().expect("the program has a folder"))
        .expect("the program folder is created");
    fs::copy(BINARY, &program).expect("the binary is copied");
    let port = free_port();
    let config = format!(
        "[serve.server]\nport = {port}\nname = \"{SERVER_NAME}\"\nproject = \"{PROJECT}\"\n"
    );
    fs::write(root.join("osq.toml"), config).expect("the config is written");
    Scratch {
        root,
        home,
        program,
        port,
    }
}

/// A loopback port that was free a moment ago.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    listener
        .local_addr()
        .expect("the listener has an address")
        .port()
}

/// Runs the copied binary in the scratch project with the scratch home.
fn run_binary(scratch: &Scratch, args: &[&str]) -> Output {
    Command::new(&scratch.program)
        .args(args)
        .current_dir(&scratch.root)
        .env("HOME", &scratch.home)
        .output()
        .expect("the binary runs")
}

/// The standard output of a process run as text.
fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

/// The standard error of a process run as text.
fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8")
}

/// Waits for a condition, checking every 50 milliseconds.
fn wait_for(what: &str, mut condition: impl FnMut() -> bool) {
    let started = Instant::now();
    while started.elapsed() < WAIT {
        if condition() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("{what} holds before the limit");
}

/// Gets one path as JSON, or none when the server gave no readable answer.
fn get_json(address: SocketAddr, path: &str) -> Option<Value> {
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(300)).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    let host = format!("127.0.0.1:{}", address.port());
    let request = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).ok()?;
    stream.flush().ok()?;
    let mut raw = String::new();
    stream.read_to_string(&mut raw).ok()?;
    let (head, body) = raw.split_once("\r\n\r\n")?;
    let status: u16 = head
        .lines()
        .next()?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()?;
    if status != 200 {
        return None;
    }
    serde_json::from_str(body).ok()
}

/// Waits for the server document naming the server and a background loop.
fn wait_document(address: SocketAddr) -> Value {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(document) = get_json(address, &format!("/p/{PROJECT}/api/server"))
            && document["service"].is_object()
            && document["watcher"]["mode"] == "background"
        {
            return document;
        }
        assert!(
            Instant::now() < deadline,
            "the server document appears before the limit"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Asserts a server document names the server and a background loop.
fn assert_document(scratch: &Scratch, document: &Value) {
    assert_eq!(document["name"], SERVER_NAME);
    assert_eq!(document["project"], PROJECT);
    assert_eq!(document["path"], format!("/p/{PROJECT}/"));
    assert!(document["service"].is_object(), "{document}");
    assert_eq!(document["watcher"]["mode"], "background", "{document}");
    assert!(document["watcher"]["pid"].as_u64().is_some(), "{document}");
    let log = watch_state_dir(&scratch.root, &scratch.home).join("watch.log");
    assert_eq!(document["log"], log.to_string_lossy().as_ref());
}

/// Replaces the copied program with one byte more.
fn replace_program(program: &Path) {
    let permissions = fs::metadata(program)
        .expect("the copied program has metadata")
        .permissions();
    let mut bytes = fs::read(program).expect("the copied program is readable");
    bytes.push(0);
    let replacement = program.with_extension("new");
    fs::write(&replacement, bytes).expect("the replacement is written");
    fs::set_permissions(&replacement, permissions).expect("the replacement is executable");
    fs::rename(&replacement, program).expect("the replacement takes the copy's name");
}

/// Proves the built binary starts a server, keeps it through a new build and
/// stops it with its loop.
///
/// Covers: rust-cli/a-server-from-start-to-stop
#[test]
fn a_server_from_start_to_stop() {
    let scratch = scratch("a_server_from_start_to_stop");
    let guard = Guard { scratch: &scratch };
    let started = guard.scratch;
    let start = run_binary(started, &["server", "start"]);
    assert_eq!(start.status.code(), Some(0), "{}", stderr(&start));
    assert_eq!(stderr(&start), "");
    assert!(stdout(&start).contains("osq server is running in the background"));
    let address = SocketAddr::from(([127, 0, 0, 1], started.port));
    let document = wait_document(address);
    assert_document(started, &document);
    replace_program(&started.program);
    let state = watch_state_dir(&started.root, &started.home);
    let server_log = state.join("server.log");
    wait_for("the server restarts for a new build", || {
        fs::read_to_string(&server_log).is_ok_and(|text| {
            text.lines()
                .any(|line| line.ends_with(" new osq build; restarting the server"))
        })
    });
    let restarted = wait_document(address);
    assert_document(started, &restarted);
    let stopped = guard.stop();
    assert_eq!(stopped.status.code(), Some(0), "{}", stderr(&stopped));
    let lines: Vec<String> = stdout(&stopped).lines().map(str::to_owned).collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].starts_with("osq server stopped (pid ") && lines[0].ends_with(')'),
        "{}",
        lines[0]
    );
    assert!(
        lines[1].starts_with("osq watch stopped (pid ") && lines[1].ends_with(')'),
        "{}",
        lines[1]
    );
    assert!(
        TcpStream::connect_timeout(&address, Duration::from_millis(500)).is_err(),
        "nothing answers after the stop"
    );
}
