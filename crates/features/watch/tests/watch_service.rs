//! Proves the watch service's background start and stop through `WatchFeature`.

use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_feature_watch::{WatchFeature, write_service_record, write_watcher_record};
use osq_kernel_storage::{WatcherMode, watch_state_dir};

/// The fixed time the test's records name.
const NOW_MS: i64 = 1_793_872_800_000;

/// The longest a file or a line waits to appear or go.
const WAIT: Duration = Duration::from_secs(3);

/// A supervisor stand-in that ignores `TERM` and ends once its record is gone.
const SUPERVISOR_ENDS: &str = "trap '' TERM\n\
i=0\n\
while [ ! -e \"$1\" ] && [ \"$i\" -lt 100 ]; do sleep 0.1; i=$((i + 1)); done\n\
printf 'watching\\n' > \"$3\"\n\
i=0\n\
while [ -e \"$1\" ] && [ \"$i\" -lt 100 ]; do sleep 0.1; i=$((i + 1)); done\n\
printf 'saw-stop\\n' > \"$2\"\n";

/// A supervisor stand-in that only counts, so it outlives its stop wait.
const SUPERVISOR_COUNTS: &str = "i=0\n\
while [ \"$i\" -lt 100 ]; do sleep 0.1; i=$((i + 1)); done\n";

/// A task stand-in that counts in its own group and never reads a record.
const TASK_STAYS: &str = "i=0\n\
while [ \"$i\" -lt 100 ]; do sleep 0.1; i=$((i + 1)); done\n";

/// A fresh scratch case: a project folder, a home folder and the crate's fake
/// supervisor as its program.
struct Case {
    /// The project root the feature runs on.
    root: PathBuf,
    /// The home folder the records live under.
    home: PathBuf,
    /// The crate's committed fake supervisor.
    program: PathBuf,
    /// The project's watch state folder.
    dir: PathBuf,
}

impl Case {
    /// Creates an empty case named for its test.
    fn new(name: &str) -> Self {
        let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("watch_service")
            .join(name);
        let _ = fs::remove_dir_all(&base);
        let root = base.join("project");
        let home = base.join("home");
        fs::create_dir_all(&root).expect("the project folder is created");
        fs::create_dir_all(&home).expect("the home folder is created");
        let dir = watch_state_dir(&root, &home);
        Self {
            root,
            home,
            program: fake_supervisor(),
            dir,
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

    /// The service's log.
    fn log(&self) -> PathBuf {
        self.dir.join("watch.log")
    }
}

/// A registry with no features.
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

/// Writes one file under a root, creating its folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("the file has a folder"))
        .expect("the file's folder is created");
    fs::write(path, text).expect("the file is written");
}

/// The entries in a folder, sorted.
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

/// Runs `watch` with the given arguments.
fn run(case: &Case, arguments: &[&str]) -> Result<Output, FeatureError> {
    let args = arguments
        .iter()
        .map(|argument| (*argument).to_owned())
        .collect();
    case.feature()
        .run(&Invocation::new(&case.root, "watch", args))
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

/// The process group field, field 5, of a live process's stat file.
fn process_group(pid: u32) -> u32 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("the pid has a stat file");
    let mut fields = stat
        .rsplit_once(')')
        .expect("a stat file has a command field")
        .1
        .split_whitespace();
    fields.next().expect("a stat file has a state field");
    fields.next().expect("a stat file has a parent field");
    fields
        .next()
        .expect("a stat file has a group field")
        .parse()
        .expect("the group field is a number")
}

/// Whether a pid is still in the process table.
fn alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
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

/// Proves the start detaches the fake supervisor, records the line and writes
/// no record.
///
/// Covers: rust-watch/service-start
#[test]
fn service_start() {
    let case = Case::new("start");
    case.project("[watch]\n");
    let output = run(&case, &["--background"]).expect("the service starts");
    let prefix = "osq watch is running in the background (pid ";
    let rest = output
        .text
        .strip_prefix(prefix)
        .expect("the line starts with the service line");
    let (pid, _) = rest.split_once("). Log: ").expect("the line names the log");
    let pid: u32 = pid.parse().expect("the line names a pid");
    assert_eq!(
        output.text,
        format!("{prefix}{pid}). Log: {}\n", case.log().display())
    );
    let started = case.root.join("fake-supervisor-started");
    wait_for("the fake supervisor records its start", || {
        fs::read_to_string(&started).is_ok_and(|text| text.ends_with('\n'))
    });
    let line = fs::read_to_string(&started).expect("the fake supervisor's record reads");
    let mut fields = line.trim_end().splitn(3, '\t');
    let recorded = fields.next().expect("the record names a pid");
    let arguments = fields.next().expect("the record names its arguments");
    let folder = fields.next().expect("the record names its folder");
    assert_eq!(
        recorded.parse::<u32>().expect("the record names a pid"),
        pid
    );
    assert_eq!(arguments, "watch --supervisor");
    assert_eq!(folder, case.root.to_string_lossy());
    wait_for("the fake supervisor greets through the log", || {
        fs::read_to_string(case.log())
            .unwrap_or_default()
            .contains("supervisor says hello\n")
    });
    assert_eq!(
        process_group(pid),
        pid,
        "the supervisor leads its own group"
    );
    assert!(
        !case.dir.join("service.json").exists(),
        "the start writes no record"
    );
}

/// Proves a live record and a missing program refuse the start, so the fake
/// supervisor never starts.
///
/// Covers: rust-watch/service-start-refused
#[test]
fn service_start_refused() {
    let pid = std::process::id();
    for row in ["service", "watcher"] {
        let case = Case::new(&format!("refused-{row}"));
        case.project("[watch]\n");
        if row == "service" {
            write_service_record(&case.dir, pid, NOW_MS, Path::new("/l/watch.log"))
                .expect("the service record is written");
        } else {
            write_watcher_record(&case.dir, pid, WatcherMode::Terminal, NOW_MS)
                .expect("the watcher record is written");
        }
        let expected = if row == "service" {
            format!(
                "watch failed: osq watch is already running in the background (pid {pid}). Log: /l/watch.log. Stop it with osq watch --stop"
            )
        } else {
            format!("watch failed: osq watch is already running in a terminal (pid {pid})")
        };
        let error = run(&case, &["--background"]).expect_err("the live record refuses the start");
        assert_eq!(error.to_string(), expected, "{row}");
        assert!(
            !case.root.join("fake-supervisor-started").exists(),
            "{row}: the fake supervisor never starts"
        );
    }
    let case = Case::new("refused-missing");
    case.project("[watch]\n");
    let error = case
        .feature()
        .with_program(case.root.join("missing-osq"))
        .run(&Invocation::new(
            &case.root,
            "watch",
            vec!["--background".to_owned()],
        ))
        .expect_err("a missing program refuses the start");
    assert!(
        error
            .to_string()
            .starts_with("watch failed: cannot start the watch service: "),
        "{error}"
    );
    assert!(!case.root.join("fake-supervisor-started").exists());
}

/// Proves a stop with no live service changes nothing.
///
/// Covers: rust-watch/stop-with-no-service
#[test]
fn stop_with_no_service() {
    let case = Case::new("stop-none");
    let output = run(&case, &["--stop"]).expect("the stop returns");
    assert_eq!(
        output,
        Output::text("osq watch is not running in the background\n")
    );
    assert_eq!(entries(&case.root), Vec::<String>::new());
    assert_eq!(entries(&case.home), Vec::<String>::new());
}

/// Proves a stop ends a supervisor that reads its record and kills one that
/// does not, while the task's own group stays alive.
///
/// Covers: rust-watch/service-stops
#[test]
fn service_stops() {
    let case = Case::new("stop-ends");
    case.project("[watch]\nstopWaitSeconds = 5\n");
    let record = case.dir.join("service.json");
    let saw_stop = case.root.join("saw-stop");
    let watching = case.root.join("watching");
    let mut supervisor = StandIn::start(
        &case.root,
        SUPERVISOR_ENDS,
        &[record.as_path(), saw_stop.as_path(), watching.as_path()],
    );
    write_service_record(&case.dir, supervisor.pid, NOW_MS, &case.log())
        .expect("the service record is written");
    wait_for("the supervisor watches the record", || watching.exists());
    let task = StandIn::start(&case.root, TASK_STAYS, &[]);
    let started = Instant::now();
    let output = run(&case, &["--stop"]).expect("the stop returns");
    let elapsed = started.elapsed();
    assert_eq!(
        output,
        Output::text(format!("osq watch stopped (pid {})\n", supervisor.pid))
    );
    assert!(
        elapsed < Duration::from_secs(3),
        "the stop ends in under 3 seconds, took {elapsed:?}"
    );
    assert!(!record.exists(), "the service record is gone");
    assert!(saw_stop.exists(), "the supervisor saw the record go");
    assert!(
        supervisor.ended_within(Duration::from_secs(1)),
        "the supervisor ends within one second of the stop"
    );
    assert!(alive(task.pid), "the task stand-in is still alive");

    let case = Case::new("stop-kills");
    case.project("[watch]\nstopWaitSeconds = 1\n[timeouts]\nharnessKillGracePeriodMs = 300\n");
    let record = case.dir.join("service.json");
    let mut supervisor = StandIn::start(&case.root, SUPERVISOR_COUNTS, &[]);
    write_service_record(&case.dir, supervisor.pid, NOW_MS, &case.log())
        .expect("the service record is written");
    let task = StandIn::start(&case.root, TASK_STAYS, &[]);
    let output = run(&case, &["--stop"]).expect("the stop returns");
    assert_eq!(
        output,
        Output::text(format!(
            "osq watch did not stop within 1s and was stopped by signal (pid {})\n",
            supervisor.pid
        ))
    );
    assert!(!record.exists(), "the service record is gone");
    assert!(
        supervisor.ended_within(Duration::from_secs(1)),
        "the supervisor ends within one second of the stop"
    );
    assert!(alive(task.pid), "the task stand-in is still alive");
}
