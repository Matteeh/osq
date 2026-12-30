//! Proves `serve --server` answers as its site, ends when its record goes and
//! ends with code 75 when its program file is replaced by a new build.

mod client;

use std::fs;
use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_kernel_storage::watch_state_dir;
use osq_server::ServeFeature;
use serde_json::{Value, json};

/// The env var that makes `server_worker` run `serve --server` as a child.
const WORKER_ROOT: &str = "OSQ_SERVER_WORKER_ROOT";

/// How long a worker waits before ending itself.
const WORKER_LIFETIME: Duration = Duration::from_secs(20);

/// How long a test waits for an answer or an exit.
const WAIT: Duration = Duration::from_secs(10);

/// How long the exit wait sleeps between checks.
const POLL: Duration = Duration::from_millis(20);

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
    fn commands(&self) -> Vec<osq_core::Command> {
        Vec::new()
    }

    /// The feature runs no commands.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }
}

/// Runs `serve --server` in this test process when the env var names a root.
///
/// Covers: rust-server/server-mode-ends
#[test]
fn server_worker() {
    let Some(root) = std::env::var_os(WORKER_ROOT) else {
        return;
    };
    let _ = thread::spawn(|| {
        thread::sleep(WORKER_LIFETIME);
        std::process::exit(2);
    });
    let feature = ServeFeature::new(empty_registry);
    let result = feature.run(&Invocation::new(
        PathBuf::from(root),
        "serve",
        vec!["--server".to_owned()],
    ));
    let code = match result {
        Ok(output) => output.code,
        Err(_) => 1,
    };
    std::process::exit(code);
}

/// Picks a free loopback port by binding an ephemeral listener and dropping it.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    listener
        .local_addr()
        .expect("the listener has an address")
        .port()
}

/// Creates a scratch project, home and executable copy of this test binary.
fn fixture(name: &str, extra: &str) -> (PathBuf, PathBuf, PathBuf, u16) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("server_worker")
        .join(name);
    let _ = fs::remove_dir_all(&base);
    let root = base.join("box");
    let home = base.join("home");
    fs::create_dir_all(root.join("openspec")).expect("the openspec folder is created");
    fs::create_dir_all(&home).expect("the home is created");
    let port = free_port();
    fs::write(
        root.join("osq.toml"),
        format!("[serve.server]\nport = {port}\n{extra}"),
    )
    .expect("the config is written");
    let current = std::env::current_exe().expect("the test binary names itself");
    let program = base.join("osq");
    fs::copy(&current, &program).expect("the test binary is copied");
    let permissions = fs::metadata(&current)
        .expect("the test binary has metadata")
        .permissions();
    fs::set_permissions(&program, permissions).expect("the copy is executable");
    (root, home, program, port)
}

/// Writes a live `server.json` naming this test process.
fn write_server_record(root: &Path, home: &Path) {
    let dir = watch_state_dir(root, home);
    fs::create_dir_all(&dir).expect("the watch state folder is created");
    let pid = std::process::id();
    let record = format!(
        r#"{{"pid":{pid},"startedAt":"2026-12-30T00:00:00.000Z","log":"/l/server.log","url":"http://127.0.0.1:1/p/box/"}}"#
    );
    fs::write(dir.join("server.json"), record).expect("the server record is written");
}

/// Starts the copied test binary as the server worker on a root.
fn spawn_worker(
    program: &Path,
    root: &Path,
    home: &Path,
) -> (Child, Receiver<String>, JoinHandle<()>) {
    let mut child = Command::new(program)
        .args(["--exact", "server_worker", "--nocapture"])
        .env(WORKER_ROOT, root)
        .env("HOME", home)
        .stdout(Stdio::piped())
        .spawn()
        .expect("the worker starts");
    let stdout = child.stdout.take().expect("the worker has piped output");
    let (sender, receiver) = mpsc::channel();
    let reader = thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else {
                break;
            };
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    (child, receiver, reader)
}

/// Waits for the worker to print its loopback address.
fn wait_for_address(receiver: &Receiver<String>) -> SocketAddr {
    let deadline = Instant::now() + WAIT;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        assert!(!remaining.is_zero(), "the worker printed no address");
        let line = receiver
            .recv_timeout(remaining)
            .expect("the worker prints its address");
        let Some(start) = line.find("http://") else {
            continue;
        };
        let rest = &line[start + "http://".len()..];
        let host = rest.split_whitespace().next().unwrap_or(rest);
        if let Ok(address) = host.trim_end_matches('/').parse::<SocketAddr>() {
            return address;
        }
    }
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
            panic!("the worker did not end");
        }
        thread::sleep(POLL);
    }
}

/// Reads one JSON document from a loopback path with the server's own Host.
fn get_json(address: SocketAddr, path: &str) -> Value {
    let host = format!("127.0.0.1:{}", address.port());
    let response = client::request(address, "GET", path, &[("Host", &host)]);
    assert_eq!(response.status, 200, "{path}: {}", response.body);
    assert_eq!(
        response.header("content-type"),
        Some("application/json; charset=utf-8")
    );
    assert_eq!(response.header("cache-control"), Some("no-store"));
    serde_json::from_str(&response.body).expect("the answer is JSON")
}

/// The machine's name as `/proc/sys/kernel/hostname` has it.
fn machine_name() -> String {
    fs::read_to_string("/proc/sys/kernel/hostname")
        .expect("the hostname file is readable")
        .trim()
        .to_owned()
}

/// Asserts the commands path answers a fresh 64-hex-digit write token.
fn assert_command_token(address: SocketAddr) {
    let document = get_json(address, "/api/commands");
    let token = document["token"]
        .as_str()
        .expect("the commands document carries a token");
    assert_eq!(token.len(), 64);
    assert!(
        token
            .chars()
            .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character))
    );
}

/// Replaces the copied program with one byte more, keeping its modified time.
fn replace_program(program: &Path, modified: SystemTime) {
    let mut bytes = fs::read(program).expect("the copy is readable");
    bytes.push(0);
    let replacement = program.with_extension("new");
    fs::write(&replacement, bytes).expect("the replacement is written");
    let permissions = fs::metadata(program)
        .expect("the copy has metadata")
        .permissions();
    fs::set_permissions(&replacement, permissions).expect("the replacement is executable");
    let file = fs::File::options()
        .write(true)
        .open(&replacement)
        .expect("the replacement opens");
    file.set_modified(modified)
        .expect("the replacement keeps its modified time");
    drop(file);
    fs::rename(&replacement, program).expect("the replacement takes the copy's name");
}

/// Proves server mode runs with its record and ends with 0 when it goes.
fn record_run() {
    let (root, home, program, port) = fixture("record", "");
    write_server_record(&root, &home);
    let (mut child, receiver, reader) = spawn_worker(&program, &root, &home);
    let address = wait_for_address(&receiver);
    assert_eq!(address.port(), port);
    let log = watch_state_dir(&root, &home)
        .join("watch.log")
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        get_json(address, "/p/box/api/server"),
        json!({
            "name": machine_name(),
            "project": "box",
            "path": "/p/box/",
            "service": null,
            "watcher": null,
            "log": log,
        })
    );
    assert_command_token(address);
    thread::sleep(Duration::from_millis(800));
    assert!(
        child
            .try_wait()
            .expect("the worker can be checked")
            .is_none(),
        "the server runs on while its record is there"
    );
    fs::remove_file(watch_state_dir(&root, &home).join("server.json"))
        .expect("the server record is removed");
    let status = wait_for_exit(&mut child);
    reader.join().expect("the output reader ends");
    assert_eq!(status.code(), Some(0), "the worker ended with {status:?}");
}

/// Proves server mode uses its configured site and ends with 75 on a new size.
fn size_run() {
    let (root, home, program, port) =
        fixture("size", "name = \"Box one\"\nproject = \"my-project\"\n");
    write_server_record(&root, &home);
    let (mut child, receiver, reader) = spawn_worker(&program, &root, &home);
    let address = wait_for_address(&receiver);
    assert_eq!(address.port(), port);
    let log = watch_state_dir(&root, &home)
        .join("watch.log")
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        get_json(address, "/p/my-project/api/server"),
        json!({
            "name": "Box one",
            "project": "my-project",
            "path": "/p/my-project/",
            "service": null,
            "watcher": null,
            "log": log,
        })
    );
    assert_command_token(address);
    let before = fs::metadata(&program).expect("the copy has metadata");
    let modified = before.modified().expect("the copy has a modified time");
    replace_program(&program, modified);
    let after = fs::metadata(&program).expect("the replacement has metadata");
    assert_eq!(after.len(), before.len() + 1);
    assert_eq!(after.modified().expect("modified time"), modified);
    let status = wait_for_exit(&mut child);
    reader.join().expect("the output reader ends");
    assert_eq!(status.code(), Some(75), "the worker ended with {status:?}");
}

/// Proves a missing program is no build and a new modified time is code 75.
fn time_run() {
    let (root, home, program, _port) = fixture("time", "");
    write_server_record(&root, &home);
    let (mut child, receiver, reader) = spawn_worker(&program, &root, &home);
    let address = wait_for_address(&receiver);
    assert_command_token(address);
    let before = fs::metadata(&program).expect("the copy has metadata");
    let modified = before.modified().expect("the copy has a modified time");
    let bytes = fs::read(&program).expect("the copy is readable");
    fs::remove_file(&program).expect("the copy is removed");
    thread::sleep(Duration::from_millis(1200));
    assert!(
        child
            .try_wait()
            .expect("the worker can be checked")
            .is_none(),
        "a missing program is no new build"
    );
    let restored = program.with_extension("restored");
    fs::write(&restored, bytes).expect("the copy is restored");
    fs::set_permissions(&restored, before.permissions()).expect("the copy is executable");
    let file = fs::File::options()
        .write(true)
        .open(&restored)
        .expect("the restored copy opens");
    file.set_modified(modified)
        .expect("the restored copy keeps its modified time");
    drop(file);
    fs::rename(&restored, &program).expect("the restored copy takes its name");
    let stamp = fs::metadata(&program).expect("the copy has metadata");
    assert_eq!(stamp.len(), before.len());
    assert_eq!(stamp.modified().expect("modified time"), modified);
    thread::sleep(Duration::from_millis(700));
    assert!(
        child
            .try_wait()
            .expect("the worker can be checked")
            .is_none(),
        "the same stamp is no new build"
    );
    let later = modified + Duration::from_secs(2);
    let file = fs::File::options()
        .write(true)
        .open(&program)
        .expect("the restored copy opens");
    file.set_modified(later).expect("the modified time is set");
    drop(file);
    let status = wait_for_exit(&mut child);
    reader.join().expect("the output reader ends");
    assert_eq!(status.code(), Some(75), "the worker ended with {status:?}");
}

/// Proves server mode answers as its site and ends for its record or a build.
///
/// Covers: rust-server/server-mode-ends
#[test]
fn server_mode_ends() {
    record_run();
    size_run();
    time_run();
}
