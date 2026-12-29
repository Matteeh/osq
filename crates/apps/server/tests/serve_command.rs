//! Proves the serve feature's command data, its refusals and serving until a
//! signal in a child process over real loopback connections.

mod client;
mod offers;

use std::fs;
use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use osq_core::{Access, CommandGroup, Feature, FeatureError, Invocation, Output};
use osq_server::ServeFeature;

/// The env var that makes `serve_worker` run the command as a child.
const WORKER_ROOT: &str = "OSQ_SERVE_WORKER_ROOT";

/// How long the worker waits before ending itself.
const WORKER_LIFETIME: Duration = Duration::from_secs(20);

/// How long a test waits for an answer or an exit before failing.
const WAIT: Duration = Duration::from_secs(10);

/// How long the exit wait sleeps between checks.
const POLL: Duration = Duration::from_millis(20);

/// The osq.toml a serving test writes.
const SERVE_CONFIG: &str = "[serve]\nport = 0\nallowedHosts = [\"box.lan\"]\n";

/// Creates an empty scratch root named `box` for one test.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("serve_command")
        .join(name)
        .join("box");
    let parent = root.parent().expect("the scratch root has a parent");
    let _ = fs::remove_dir_all(parent);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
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

/// Asserts the result is the serve feature's usage refusal with a message.
fn assert_usage(result: &Result<Output, FeatureError>, message: &str) {
    assert_eq!(result, &Err(FeatureError::usage("serve", message)));
}

/// Proves the feature's name and its one command's data.
///
/// Covers: rust-server/serve-command-data
#[test]
fn serve_command_data() {
    let feature = ServeFeature::new(offers::registry);
    assert_eq!(feature.name(), "serve");
    let commands = feature.commands();
    assert_eq!(commands.len(), 1);
    let command = &commands[0];
    assert_eq!(command.name, "serve");
    assert_eq!(command.group, CommandGroup::SetupAndRunning);
    assert_eq!(
        command.summary,
        "answer the project's documents over HTTP on this machine"
    );
    assert_eq!(command.usage, "[--port <port>]");
    assert_eq!(command.access, Access::Local);
    assert_eq!(command.arguments, Vec::<osq_core::CommandArgument>::new());
    assert_eq!(command.options.len(), 1);
    assert_eq!(command.options[0].term, "--port <port>");
    assert_eq!(
        command.options[0].description,
        "listen on this port instead of serve.port"
    );
}

/// Proves every row of the serve refusal table.
///
/// Covers: rust-server/serve-refusals
#[test]
fn serve_refusals() {
    let empty = scratch("refusals_empty");
    let cases: [(&[&str], &str); 5] = [
        (&["--open"], "expected [--port <port>]"),
        (&["--port"], "expected [--port <port>]"),
        (&["--open", "1"], "expected [--port <port>]"),
        (
            &["--port", "65536"],
            "the port must be an integer from 0 through 65535",
        ),
        (
            &["--port", "x"],
            "the port must be an integer from 0 through 65535",
        ),
    ];
    for (args, message) in cases {
        assert_usage(&run(&empty, "serve", args), message);
    }

    let missing = run(&empty, "serve", &[]);
    assert_eq!(
        missing,
        Err(FeatureError::failed(
            "serve",
            format!(
                "no openspec folder in {}; run osq init first",
                empty.display()
            )
        ))
    );

    let bad_config = project("refusals_config", Some("[serve]\nport = -1\n"));
    assert_eq!(
        run(&bad_config, "serve", &[]),
        Err(FeatureError::failed(
            "serve",
            "serve.port must be an integer from 0 through 65535"
        ))
    );

    let held_project = project("refusals_port", None);
    let held = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    let port = held
        .local_addr()
        .expect("the listener has an address")
        .port();
    let port_text = port.to_string();
    match run(&held_project, "serve", &["--port", &port_text]) {
        Err(FeatureError::Failed {
            command, message, ..
        }) => {
            assert_eq!(command, "serve");
            assert!(
                message.starts_with(&format!("cannot listen on 127.0.0.1:{port}: ")),
                "message was {message}"
            );
        }
        other => panic!("expected a failed serve, got {other:?}"),
    }

    assert_eq!(
        run(&empty, "watch", &[]),
        Err(FeatureError::unknown_command("watch"))
    );
}

/// Runs the serve command in this test process when the env var names a root.
///
/// Covers: rust-server/serving-until-a-signal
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
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("http://") {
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

/// Runs the worker once, checks both hosts answer, and stops it with a signal.
fn run_until_signal(signal: &str) {
    let root = project(&format!("serving_{signal}"), Some(SERVE_CONFIG));
    let (mut child, receiver, reader) = spawn_worker(&root);
    let address = wait_for_address(&receiver);
    assert!(address.ip().is_loopback(), "the address is loopback");
    assert_ne!(address.port(), 4173, "port 0 picks another port");

    let own_host = format!("127.0.0.1:{}", address.port());
    let first = client::request(address, "GET", "/api/echo/hi", &[("Host", &own_host)]);
    assert_eq!(first.status, 200, "the own host answers");
    assert_eq!(
        first.header("content-type"),
        Some("application/json; charset=utf-8")
    );
    let second = client::request(address, "GET", "/p/box/api/echo/hi", &[("Host", "box.lan")]);
    assert_eq!(second.status, 200, "the allowed host answers");
    assert!(second.body.contains("\"operation\":\"echo\""));

    send_signal(child.id(), signal);
    let status = wait_for_exit(&mut child);
    reader.join().expect("the output reader ends");
    assert!(status.success(), "the worker ended with {status:?}");
}

/// Proves serve answers on loopback and ends with code 0 on SIGINT and SIGTERM.
///
/// Covers: rust-server/serving-until-a-signal
#[test]
fn serving_until_a_signal() {
    run_until_signal("INT");
    run_until_signal("TERM");
}
