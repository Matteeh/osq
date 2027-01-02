//! Proves `osq server` runs, refuses, stops and supervises the server.

use std::fs;
use std::net::TcpListener;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_feature_watch::{
    WatchFeature, record_names_pid, remove_watch_record, write_server_record, write_service_record,
    write_watcher_record,
};
use osq_kernel_storage::{WatcherMode, read_server_record, watch_state_dir};

/// The fixed time the test's records name.
const NOW_MS: i64 = 1_793_872_800_000;

/// The longest a file or a line waits to appear or go.
const WAIT: Duration = Duration::from_secs(3);

/// The longest a run that should end may take.
const LIMIT: Duration = Duration::from_secs(10);

/// A supervisor stand-in that ignores `TERM` and ends once its record is gone.
const SUPERVISOR_ENDS: &str = "trap '' TERM\n\
i=0\n\
while [ ! -e \"$1\" ] && [ \"$i\" -lt 100 ]; do sleep 0.1; i=$((i + 1)); done\n\
printf 'watching\\n' > \"$3\"\n\
i=0\n\
while [ -e \"$1\" ] && [ \"$i\" -lt 100 ]; do sleep 0.1; i=$((i + 1)); done\n\
printf 'saw-stop\\n' > \"$2\"\n";

/// A server stand-in that only counts, so it outlives its stop wait.
const SUPERVISOR_COUNTS: &str = "i=0\n\
while [ \"$i\" -lt 40 ]; do sleep 0.1; i=$((i + 1)); done\n";

/// A fresh scratch case: a project folder, a home folder, a program and a
/// free loopback port.
struct Case {
    /// The project root the feature runs on.
    root: PathBuf,
    /// The home folder the records live under.
    home: PathBuf,
    /// The crate's committed fake supervisor.
    program: PathBuf,
    /// The project's watch state folder.
    dir: PathBuf,
    /// A loopback port no program holds yet.
    port: u16,
}

impl Case {
    /// Creates an empty case named for its test.
    fn new(name: &str) -> Self {
        let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("server_service")
            .join(name);
        let _ = fs::remove_dir_all(&base);
        let root = base.join("box");
        let home = base.join("home");
        fs::create_dir_all(&root).expect("the project folder is created");
        fs::create_dir_all(&home).expect("the home folder is created");
        let dir = watch_state_dir(&root, &home);
        Self {
            root,
            home,
            program: fake_supervisor(),
            dir,
            port: free_port(),
        }
    }

    /// Makes the case a project with an `openspec` folder and a config.
    fn project(&self, config: &str) {
        fs::create_dir_all(self.root.join("openspec").join("changes"))
            .expect("the project's changes folder is created");
        write(&self.root, "osq.toml", config);
    }

    /// The feature, with this case's home and program.
    fn feature(&self) -> WatchFeature {
        WatchFeature::new(no_features)
            .with_home(&self.home)
            .with_program(&self.program)
    }

    /// The server's log.
    fn server_log(&self) -> PathBuf {
        self.dir.join("server.log")
    }

    /// The watch service's log.
    fn watch_log(&self) -> PathBuf {
        self.dir.join("watch.log")
    }
}

/// A registry that gives no feature.
fn no_features() -> Vec<Box<dyn Feature>> {
    Vec::new()
}

/// The path of the crate's committed fake supervisor.
fn fake_supervisor() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("fake-supervisor")
        .join("run.sh")
}

/// The path of the crate's committed fake server.
fn fake_server() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("fake-server")
        .join("run.sh")
}

/// A loopback port that was free a moment ago.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    listener
        .local_addr()
        .expect("the listener has an address")
        .port()
}

/// Writes one file under a root, creating its folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("the file has a folder"))
        .expect("the file's folder is created");
    fs::write(path, text).expect("the file is written");
}

/// The entries in a folder, sorted, or nothing when it does not exist.
fn entries(folder: &Path) -> Vec<String> {
    let Ok(read) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = read
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Runs `server` with the given arguments.
fn run(case: &Case, arguments: &[&str]) -> Result<Output, FeatureError> {
    let args: Vec<String> = arguments
        .iter()
        .map(|argument| (*argument).to_owned())
        .collect();
    case.feature()
        .run(&Invocation::new(&case.root, "server", args))
}

/// Runs `server` with the case's feature changed to another program.
fn run_with_program(
    case: &Case,
    program: &Path,
    arguments: &[&str],
) -> Result<Output, FeatureError> {
    let args: Vec<String> = arguments
        .iter()
        .map(|argument| (*argument).to_owned())
        .collect();
    WatchFeature::new(no_features)
        .with_home(&case.home)
        .with_program(program)
        .run(&Invocation::new(&case.root, "server", args))
}

/// Waits for a condition, checking every 20 milliseconds.
fn wait_for(what: &str, mut condition: impl FnMut() -> bool) {
    let started = Instant::now();
    while started.elapsed() < WAIT {
        if condition() {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("{what} happens before the limit");
}

/// The lines recorded by a fake program's starts.
fn started_lines(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join("fake-supervisor-started"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The fields of one fake supervisor start line: pid, arguments and folder.
fn started_fields(line: &str) -> (u32, String, String) {
    let mut fields = line.splitn(3, '\t');
    let pid = fields
        .next()
        .expect("the line names a pid")
        .parse()
        .expect("the pid is a number");
    let arguments = fields
        .next()
        .expect("the line names its arguments")
        .to_owned();
    let folder = fields.next().expect("the line names its folder").to_owned();
    (pid, arguments, folder)
}

/// Reads a fake server's start lines as pid, arguments and folder.
fn fake_server_starts(root: &Path) -> Vec<(u32, String, String)> {
    fs::read_to_string(root.join("fake-server-started"))
        .unwrap_or_default()
        .lines()
        .map(started_fields)
        .collect()
}

/// The watch line, asserting the log and giving the pid.
fn parse_watch_line(line: &str, log: &Path) -> u32 {
    let rest = line
        .strip_prefix("osq watch is running in the background (pid ")
        .expect("the line starts with the watch line");
    let (pid, tail) = rest.split_once("). Log: ").expect("the line names the log");
    assert_eq!(tail, log.to_string_lossy());
    pid.parse().expect("the line names a pid")
}

/// The server line, asserting its port, project and log and giving the pid.
fn parse_server_line(line: &str, port: u16, log: &Path) -> u32 {
    let rest = line
        .strip_prefix("osq server is running in the background (pid ")
        .expect("the line starts with the server line");
    let tail = format!(
        ") at http://127.0.0.1:{port}/p/box/. Log: {}",
        log.to_string_lossy()
    );
    let (pid, extra) = rest.split_once(&tail).expect("the line names the address");
    assert!(extra.is_empty(), "the line ends after the log: {extra:?}");
    pid.parse().expect("the line names a pid")
}

/// Proves the server argument errors come before any read or write, and a
/// refused config names the server command.
///
/// Covers: rust-watch/server-arguments
#[test]
fn server_arguments() {
    let rows: [&[&str]; 4] = [&[], &["restart"], &["start", "stop"], &["start", "x"]];
    for (index, arguments) in rows.iter().enumerate() {
        let case = Case::new(&format!("arguments-{index}"));
        case.project("maxConcurrency = 0\n");
        let error = run(&case, arguments).expect_err("the arguments are refused");
        assert_eq!(
            error.to_string(),
            "usage of server: expected start or stop",
            "{arguments:?}"
        );
        assert_eq!(entries(&case.home), Vec::<String>::new(), "{arguments:?}");
    }
    let case = Case::new("arguments-config");
    case.project("maxConcurrency = 0\n");
    let error = run(&case, &["start"]).expect_err("the config is refused");
    assert_eq!(
        error.to_string(),
        "server failed: maxConcurrency must be a positive integer"
    );
    let other = case
        .feature()
        .run(&Invocation::new(
            &case.root,
            "other",
            vec!["start".to_owned()],
        ))
        .expect_err("another command is refused");
    assert_eq!(other.to_string(), "unknown command: other");
}

/// Proves `server.json` holds the fixed keys, timestamp and newline, and can
/// be found and removed by the record helpers under the name `server`.
///
/// Covers: rust-watch/written-server-record
#[test]
fn written_server_record() {
    let case = Case::new("record");
    write_server_record(
        &case.dir,
        7,
        NOW_MS,
        Path::new("/l/server.log"),
        "http://u/",
    )
    .expect("the server record is written");
    assert_eq!(
        fs::read_to_string(case.dir.join("server.json")).expect("the server record reads"),
        "{\"log\":\"/l/server.log\",\"pid\":7,\"startedAt\":\"2026-11-05T10:00:00.000Z\",\"url\":\"http://u/\"}\n"
    );
    assert!(record_names_pid(&case.dir, "server", 7));
    assert!(remove_watch_record(&case.dir, "server", 7).expect("the server record is removed"));
    assert!(!case.dir.join("server.json").exists());
}

/// Proves a fresh start starts the loop service and the server, prints both
/// lines and writes both logs.
///
/// Covers: rust-watch/server-starts
#[test]
fn server_starts() {
    starts_fresh();
    starts_with_record("watcher");
    starts_with_record("service");
}

/// The first start row: a project with no record.
fn starts_fresh() {
    let case = Case::new("starts-fresh");
    case.project(&format!("[serve.server]\nport = {}\n", case.port));
    let output = run(&case, &["start"]).expect("the server starts");
    assert!(output.text.ends_with('\n'));
    let lines: Vec<&str> = output.text.lines().collect();
    assert_eq!(lines.len(), 2, "{}", output.text);
    let watch_pid = parse_watch_line(lines[0], &case.watch_log());
    let server_pid = parse_server_line(lines[1], case.port, &case.server_log());
    wait_for("both supervisors start", || {
        let lines = started_lines(&case.root);
        lines
            .iter()
            .any(|line| started_fields(line).1 == "watch --supervisor")
            && lines
                .iter()
                .any(|line| started_fields(line).1 == "server --supervisor")
    });
    let records = started_lines(&case.root);
    assert_eq!(records.len(), 2);
    for record in &records {
        let (pid, arguments, folder) = started_fields(record);
        assert_eq!(folder, case.root.to_string_lossy());
        if arguments == "watch --supervisor" {
            assert_eq!(pid, watch_pid);
        } else {
            assert_eq!(arguments, "server --supervisor");
            assert_eq!(pid, server_pid);
        }
    }
    wait_for("the server supervisor greets through its log", || {
        fs::read_to_string(case.server_log())
            .unwrap_or_default()
            .contains("supervisor says hello\n")
    });
    assert!(!case.dir.join("server.json").exists());
    assert!(!case.dir.join("service.json").exists());
}

/// A start row with a live record: the loop service is skipped.
fn starts_with_record(kind: &str) {
    let case = Case::new(&format!("starts-{kind}"));
    case.project(&format!("[serve.server]\nport = {}\n", case.port));
    let pid = std::process::id();
    if kind == "watcher" {
        write_watcher_record(&case.dir, pid, WatcherMode::Terminal, NOW_MS)
            .expect("the watcher record is written");
    } else {
        write_service_record(&case.dir, pid, NOW_MS, &case.watch_log())
            .expect("the service record is written");
    }
    let output = run(&case, &["start"]).expect("the server starts");
    let lines: Vec<&str> = output.text.lines().collect();
    assert_eq!(lines.len(), 1, "{kind}: {}", output.text);
    let server_pid = parse_server_line(lines[0], case.port, &case.server_log());
    wait_for("the server supervisor starts", || {
        started_lines(&case.root)
            .iter()
            .any(|line| started_fields(line).1 == "server --supervisor")
    });
    std::thread::sleep(Duration::from_millis(150));
    let records = started_lines(&case.root);
    assert_eq!(records.len(), 1, "{kind}: only the server starts");
    let (recorded, arguments, folder) = started_fields(&records[0]);
    assert_eq!(recorded, server_pid, "{kind}");
    assert_eq!(arguments, "server --supervisor", "{kind}");
    assert_eq!(folder, case.root.to_string_lossy(), "{kind}");
}

/// Proves the start refuses a live server, a busy port and a missing program
/// without starting anything.
///
/// Covers: rust-watch/server-start-refused
#[test]
fn server_start_refused() {
    refused_live_server();
    refused_port();
    refused_missing_program();
}

/// A live server record refuses the start.
fn refused_live_server() {
    let case = Case::new("refused-live");
    case.project(&format!("[serve.server]\nport = {}\n", case.port));
    let pid = std::process::id();
    write_server_record(
        &case.dir,
        pid,
        NOW_MS,
        Path::new("/l/server.log"),
        "http://u/",
    )
    .expect("the server record is written");
    let error = run(&case, &["start"]).expect_err("the live server refuses the start");
    assert_eq!(
        error.to_string(),
        format!(
            "server failed: osq server is already running (pid {pid}). Log: /l/server.log. Stop it with osq server stop"
        )
    );
    assert!(!case.root.join("fake-supervisor-started").exists());
}

/// Another program on the port refuses the start.
fn refused_port() {
    let case = Case::new("refused-port");
    let listener = TcpListener::bind("127.0.0.1:0").expect("the test binds loopback");
    let port = listener
        .local_addr()
        .expect("the listener has an address")
        .port();
    case.project(&format!("[serve.server]\nport = {port}\n"));
    let error = run(&case, &["start"]).expect_err("the busy port refuses the start");
    assert!(
        error.to_string().starts_with(&format!(
            "server failed: cannot listen on 127.0.0.1:{port}: "
        )),
        "{error}"
    );
    assert!(
        error.to_string().ends_with("; the server of another project may use it, so set another port under [serve.server] in osq.toml"),
        "{error}"
    );
    assert!(!case.root.join("fake-supervisor-started").exists());
    assert!(!case.watch_log().exists());
    assert!(!case.server_log().exists());
}

/// A program that does not exist refuses the start, naming the server.
fn refused_missing_program() {
    let case = Case::new("refused-missing");
    case.project(&format!("[serve.server]\nport = {}\n", case.port));
    let missing = case.root.join("missing-osq");
    let error = run_with_program(&case, &missing, &["start"])
        .expect_err("the missing program refuses the start");
    assert!(
        error
            .to_string()
            .starts_with("server failed: cannot start the watch service: "),
        "{error}"
    );
    assert!(!case.root.join("fake-supervisor-started").exists());

    let case = Case::new("refused-missing-server");
    case.project(&format!("[serve.server]\nport = {}\n", case.port));
    write_watcher_record(&case.dir, std::process::id(), WatcherMode::Terminal, NOW_MS)
        .expect("the watcher record is written");
    let missing = case.root.join("missing-osq");
    let error = run_with_program(&case, &missing, &["start"])
        .expect_err("the missing server program refuses the start");
    assert!(
        error
            .to_string()
            .starts_with("server failed: cannot start the server: "),
        "{error}"
    );
    assert!(!case.root.join("fake-supervisor-started").exists());
}

/// A script in its own process group, waited on by a thread.
struct StandIn {
    /// The script's pid, which is also its group.
    pid: u32,
    /// Sent when the script has been reaped.
    ended: Receiver<()>,
    /// Whether the script is known to have ended.
    finished: bool,
}

impl StandIn {
    /// Starts one script in its own process group and reaps it on a thread.
    fn start(folder: &Path, script: &str, arguments: &[&Path]) -> Self {
        let mut command = Command::new("/bin/sh");
        command
            .arg("-c")
            .arg(script)
            .arg("stand-in")
            .args(arguments)
            .current_dir(folder)
            .process_group(0);
        let mut child = command.spawn().expect("the stand-in starts");
        let pid = child.id();
        let (sender, ended) = mpsc::channel();
        let _waiter: JoinHandle<()> = std::thread::spawn(move || {
            let _ = child.wait();
            let _ = sender.send(());
        });
        Self {
            pid,
            ended,
            finished: false,
        }
    }

    /// Waits at most `limit` for the script to end, and records the answer.
    fn ended_within(&mut self, limit: Duration) -> bool {
        self.finished = self.ended.recv_timeout(limit).is_ok();
        self.finished
    }
}

impl Drop for StandIn {
    /// Kills and reaps a stand-in the test did not see end.
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        let _ = Command::new("kill")
            .arg("-KILL")
            .arg("--")
            .arg(format!("-{}", self.pid))
            .status();
        let _ = self.ended.recv_timeout(Duration::from_secs(1));
    }
}

/// Whether a pid is still in the process table.
fn alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

/// Proves a stop removes the server record, waits for it and then stops the
/// watch service, without ever signalling the server.
///
/// Covers: rust-watch/server-stops
#[test]
fn server_stops() {
    stop_none();
    stop_ends();
    stop_waits();
}

/// A stop with no server changes nothing and still stops the watch service.
fn stop_none() {
    let case = Case::new("stop-none");
    let output = run(&case, &["stop"]).expect("the stop returns");
    assert_eq!(
        output,
        Output::text("osq server is not running\nosq watch is not running in the background\n")
    );
    assert_eq!(entries(&case.home), Vec::<String>::new());
}

/// A stop ends a stand-in that watches its record.
fn stop_ends() {
    let case = Case::new("stop-ends");
    case.project("[watch]\nstopWaitSeconds = 5\n");
    let record = case.dir.join("server.json");
    let saw_stop = case.root.join("saw-stop");
    let watching = case.root.join("watching");
    let mut supervisor = StandIn::start(
        &case.root,
        SUPERVISOR_ENDS,
        &[record.as_path(), saw_stop.as_path(), watching.as_path()],
    );
    write_server_record(
        &case.dir,
        supervisor.pid,
        NOW_MS,
        &case.server_log(),
        "http://u/",
    )
    .expect("the server record is written");
    wait_for("the stand-in watches the record", || watching.exists());
    let started = Instant::now();
    let output = run(&case, &["stop"]).expect("the stop returns");
    let elapsed = started.elapsed();
    assert_eq!(
        output,
        Output::text(format!(
            "osq server stopped (pid {})\nosq watch is not running in the background\n",
            supervisor.pid
        ))
    );
    assert!(
        elapsed < Duration::from_secs(3),
        "the stop ends in under 3 seconds, took {elapsed:?}"
    );
    assert!(!record.exists(), "the server record is gone");
    assert!(saw_stop.exists(), "the stand-in saw the record go");
    assert!(
        supervisor.ended_within(Duration::from_secs(1)),
        "the stand-in ends within one second of the stop"
    );
}

/// A stop does not signal a stand-in that outlives its wait, and it ends by
/// itself.
fn stop_waits() {
    let case = Case::new("stop-waits");
    case.project("[watch]\nstopWaitSeconds = 1\n");
    let record = case.dir.join("server.json");
    let mut supervisor = StandIn::start(&case.root, SUPERVISOR_COUNTS, &[]);
    write_server_record(
        &case.dir,
        supervisor.pid,
        NOW_MS,
        &case.server_log(),
        "http://u/",
    )
    .expect("the server record is written");
    let started = Instant::now();
    let output = run(&case, &["stop"]).expect("the stop returns");
    let elapsed = started.elapsed();
    assert_eq!(
        output,
        Output::text(format!(
            "osq server is stopping after its running action (pid {})\nosq watch is not running in the background\n",
            supervisor.pid
        ))
    );
    assert!(
        elapsed >= Duration::from_millis(800),
        "the stop waits up to its limit, took {elapsed:?}"
    );
    assert!(!record.exists(), "the server record is gone");
    assert!(
        alive(supervisor.pid),
        "the stop sends the stand-in no signal"
    );
    assert!(
        supervisor.ended_within(LIMIT),
        "the stand-in ends by itself"
    );
}

/// A server supervisor running on its own thread, which the test ends
/// through the server record.
struct Supervisor {
    /// The project's watch state folder.
    dir: PathBuf,
    /// This process's pid, which the supervisor's record names.
    pid: u32,
    /// The run's result, sent when the thread ends.
    result: Option<Receiver<Result<Output, FeatureError>>>,
    /// The thread running the supervisor.
    handle: Option<JoinHandle<()>>,
}

impl Supervisor {
    /// Starts the server supervisor mode on its own thread.
    fn start(case: &Case) -> Self {
        let (sender, receiver) = mpsc::channel();
        let feature = WatchFeature::new(no_features)
            .with_home(&case.home)
            .with_program(fake_server());
        let root = case.root.clone();
        let handle = std::thread::spawn(move || {
            let result = feature.run(&Invocation::new(
                root,
                "server",
                vec!["--supervisor".to_owned()],
            ));
            let _ = sender.send(result);
        });
        Self {
            dir: case.dir.clone(),
            pid: std::process::id(),
            result: Some(receiver),
            handle: Some(handle),
        }
    }

    /// Removes the server record this process wrote, when it is still there.
    fn remove_record(&self) {
        if record_names_pid(&self.dir, "server", self.pid) {
            let _ = fs::remove_file(self.dir.join("server.json"));
        }
    }

    /// Waits for the run and gives its result.
    fn finish(&mut self) -> Result<Output, FeatureError> {
        let receiver = self
            .result
            .take()
            .expect("the supervisor result receiver is there");
        let result = receiver
            .recv_timeout(LIMIT)
            .unwrap_or_else(|error| panic!("the supervisor ends before the limit: {error}"));
        if let Some(handle) = self.handle.take() {
            handle.join().expect("the supervisor thread ends");
        }
        result
    }
}

impl Drop for Supervisor {
    /// Ends the supervisor through its record even when an assertion failed.
    fn drop(&mut self) {
        self.remove_record();
    }
}

/// Proves a server supervisor logs a new build, writes the server record and
/// waits for its server to end by itself after the record goes.
///
/// Covers: rust-watch/server-supervisor-waits-for-its-server
#[test]
fn server_supervisor_waits_for_its_server() {
    let case = Case::new("supervisor");
    case.project(&format!("[serve.server]\nport = {}\n", case.port));
    write(&case.root, "fake-server-mode", "build\n");
    let mut supervisor = Supervisor::start(&case);
    wait_for("the second server start", || {
        fake_server_starts(&case.root).len() >= 2
    });
    wait_for("the server is ready", || {
        case.root.join("fake-server-ready").exists()
    });
    wait_for("the new build line", || {
        fs::read_to_string(case.server_log())
            .unwrap_or_default()
            .lines()
            .any(|line| line.ends_with(" new osq build; restarting the server"))
    });
    for (_, arguments, folder) in fake_server_starts(&case.root) {
        assert_eq!(arguments, "serve --server");
        assert_eq!(folder, case.root.to_string_lossy());
    }
    let record = read_server_record(&case.root, &case.home).expect("the server record is live");
    assert_eq!(record.pid, u64::from(std::process::id()));
    assert_eq!(record.log, case.server_log().to_string_lossy());
    assert_eq!(record.url, format!("http://127.0.0.1:{}/p/box/", case.port));
    assert!(
        remove_watch_record(&case.dir, "server", std::process::id())
            .expect("the server record is removed")
    );
    let started = Instant::now();
    let output = supervisor.finish().expect("the supervisor returns");
    let elapsed = started.elapsed();
    assert_eq!(output, Output::text(""));
    assert!(
        elapsed >= Duration::from_millis(250),
        "the supervisor waited for the server, took {elapsed:?}"
    );
    assert!(case.root.join("fake-server-ended").exists());
    assert_eq!(fake_server_starts(&case.root).len(), 2);
    let log = fs::read_to_string(case.server_log()).expect("the server log reads");
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines.len(), 1, "{log}");
    assert!(lines[0].ends_with(" new osq build; restarting the server"));
}
