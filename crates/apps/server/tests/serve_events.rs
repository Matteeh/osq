//! Proves file changes reach a client of a serving process, a project that
//! cannot be watched is refused, and a signal ends the stream and the process.

mod offers;
mod stream;

use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_server::ServeFeature;
use stream::{Stream, open};

/// The env var that makes `serve_worker` run the command as a child.
const WORKER_ROOT: &str = "OSQ_SERVE_EVENTS_ROOT";

/// How long the worker waits before ending itself.
const WORKER_LIFETIME: Duration = Duration::from_secs(30);

/// How long a test waits for an answer or an exit before failing.
const WAIT: Duration = Duration::from_secs(10);

/// How long the exit wait sleeps between checks.
const POLL: Duration = Duration::from_millis(20);

/// How long a stream must stay quiet after one row's change.
const QUIET: Duration = Duration::from_millis(500);

/// The config a serving events test writes.
const SERVE_CONFIG: &str = "[serve]\nport = 0\neventDebounceMs = 300\n";

/// Creates a scratch root named `box` for one test.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("serve_events")
        .join(name)
        .join("box");
    let parent = root.parent().expect("the scratch root has a parent");
    let _ = fs::remove_dir_all(parent);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Writes one file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}

/// Creates a scratch project with an `openspec` folder and an optional config.
fn project(name: &str, config: Option<&str>) -> PathBuf {
    let root = scratch(name);
    fs::create_dir_all(root.join("openspec")).expect("the openspec folder is created");
    if let Some(text) = config {
        fs::write(root.join("osq.toml"), text).expect("the config is written");
    }
    root
}

/// Runs one command of the serve feature on a root.
fn run(root: &Path, command: &str, args: &[&str]) -> Result<Output, FeatureError> {
    let feature = ServeFeature::new(offers::registry);
    let args = args.iter().map(|arg| (*arg).to_owned()).collect();
    feature.run(&Invocation::new(root, command, args))
}

/// Runs the serve command in this test process when the env var names a root.
///
/// Covers: rust-server/file-changes-reach-a-client
#[test]
fn serve_worker() {
    let Some(root) = std::env::var_os(WORKER_ROOT) else {
        return;
    };
    let _ = thread::spawn(|| {
        thread::sleep(WORKER_LIFETIME);
        std::process::exit(2);
    });
    let root = PathBuf::from(root);
    assert_eq!(run(&root, "serve", &[]), Ok(Output::text("")));
}

/// Starts this test binary again as the serve worker on a root.
fn spawn_worker(root: &Path) -> (Child, Receiver<String>, JoinHandle<()>) {
    let program = std::env::current_exe().expect("the test binary names itself");
    let mut child = Command::new(program)
        .args(["--exact", "serve_worker", "--nocapture"])
        .env(WORKER_ROOT, root)
        .stdout(Stdio::piped())
        .spawn()
        .expect("the worker starts");
    let stdout = child.stdout.take().expect("the worker has piped output");
    let (sender, receiver) = mpsc::channel();
    let reader = thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        while reader.read_line(&mut line).is_ok_and(|count| count > 0) {
            let _ = sender.send(line.trim().to_owned());
            line.clear();
        }
        let mut rest = Vec::new();
        let _ = reader.read_to_end(&mut rest);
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
        if let Some(rest) = line.strip_prefix("http://") {
            let host = rest.strip_suffix('/').unwrap_or(rest);
            if let Ok(address) = host.parse::<SocketAddr>() {
                return address;
            }
        }
    }
}

/// Sends one signal to a child process with the `kill` program.
fn send_signal(pid: u32, signal: &str) {
    let pid = pid.to_string();
    let status = Command::new("kill")
        .args(["-s", signal, &pid])
        .status()
        .expect("the kill program runs");
    assert!(status.success(), "kill -s {signal} {pid}");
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
            panic!("the worker did not end after a signal");
        }
        thread::sleep(POLL);
    }
}

/// Reads the next `changed` event and asserts its ids.
fn assert_changed(stream: &mut Stream, ids: &str) {
    let expected = format!("event: changed\ndata: {{\"ids\":{ids}}}");
    assert_eq!(
        stream.next_event().as_deref(),
        Some(expected.as_str()),
        "one change event with the row's ids"
    );
}

/// Proves a serving process announces each row's writes once, then a signal
/// ends its stream and ends the process with code 0.
///
/// Covers: rust-server/file-changes-reach-a-client
#[test]
fn file_changes_reach_a_client() {
    let root = project("writes", Some(SERVE_CONFIG));
    let openspec = root.join("openspec");
    write(&openspec.join("changes/001-a/tasks/1.md"), "one\n");
    write(&openspec.join("changes/002-b/proposal.md"), "two\n");
    write(&openspec.join("specs/x/spec.md"), "x\n");

    let (mut child, receiver, reader) = spawn_worker(&root);
    let address = wait_for_address(&receiver);
    let host = format!("127.0.0.1:{}", address.port());
    let mut events = open(address, "/api/events", &[("Host", &host)]);
    assert_eq!(events.head.status, 200);
    assert_eq!(events.next_event().as_deref(), Some("id: osq"));

    let rows: [(&[&str], &str); 3] = [
        (
            &["changes/001-a/tasks/1.md", "changes/001-a/tasks/2.md"],
            "[1]",
        ),
        (
            &["changes/002-b/proposal.md", "changes/001-a/tasks/1.md"],
            "[1,2]",
        ),
        (&["specs/x/spec.md"], "[]"),
    ];
    for (index, (files, ids)) in rows.iter().enumerate() {
        for file in *files {
            write(&openspec.join(file), &format!("row {index} {file}\n"));
        }
        assert_changed(&mut events, ids);
        assert!(
            events.quiet(QUIET),
            "no second event within half a second for row {index}"
        );
    }

    send_signal(child.id(), "TERM");
    assert_eq!(events.next_event(), None, "the signal ends the stream");
    let status = wait_for_exit(&mut child);
    reader.join().expect("the output reader ends");
    assert!(status.success(), "the worker ended with {status:?}");
}

/// Proves a project whose `openspec` folder cannot be read is refused with
/// the folder and the watcher's error.
///
/// Covers: rust-server/a-project-that-cannot-be-watched
#[test]
fn a_project_that_cannot_be_watched() {
    let root = project("refusal", Some(SERVE_CONFIG));
    let openspec = root.join("openspec");
    let original = fs::metadata(&openspec)
        .expect("the openspec folder has metadata")
        .permissions();
    let mut none = original.clone();
    none.set_mode(0o000);
    fs::set_permissions(&openspec, none).expect("the permissions are removed");

    let result = run(&root, "serve", &[]);
    fs::set_permissions(&openspec, original).expect("the permissions are given back");

    match result {
        Err(FeatureError::Failed {
            command, message, ..
        }) => {
            assert_eq!(command, "serve");
            let prefix = format!("cannot watch {}: ", openspec.display());
            assert!(
                message.starts_with(&prefix),
                "message was {message}, expected the prefix {prefix:?}"
            );
        }
        other => panic!("expected a failed serve, got {other:?}"),
    }
}
