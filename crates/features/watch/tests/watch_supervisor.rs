//! Proves the watch supervisor starts, restarts and ends its loop.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_feature_watch::{WatchFeature, record_names_pid, write_service_record};
use osq_kernel_storage::watch_state_dir;

/// The fixed time a replaced record names.
const NOW_MS: i64 = 1_793_872_800_000;

/// The longest a supervisor run may take.
const LIMIT: Duration = Duration::from_secs(10);

/// The longest a file, a line or a process waits to appear or go.
const WAIT: Duration = Duration::from_secs(3);

/// How long the crash scenario waits to prove the first restart is still due.
const FIRST_WAIT: Duration = Duration::from_millis(500);

/// A fresh project with `openspec/changes/`, a watch config, a fake-loop mode,
/// a home and the crate's fake loop as its program.
struct Case {
    /// The project root.
    root: PathBuf,
    /// The home folder the records live under.
    home: PathBuf,
    /// The crate's fake loop.
    program: PathBuf,
    /// The project's watch state folder.
    dir: PathBuf,
}

impl Case {
    /// Creates a fresh project case named for its test and fake-loop mode.
    fn new(name: &str, mode: &str) -> Self {
        let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("watch_supervisor")
            .join(name);
        let _ = fs::remove_dir_all(&base);
        let root = base.join("project");
        let home = base.join("home");
        fs::create_dir_all(root.join("openspec").join("changes"))
            .expect("the project's changes folder is created");
        fs::create_dir_all(&home).expect("the home folder is created");
        write(&root, "fake-loop-mode", mode);
        write(&root, "osq.toml", "[watch]\n");
        let dir = watch_state_dir(&root, &home);
        Self {
            root,
            home,
            program: fake_loop(),
            dir,
        }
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

    /// The lines the fake loop appended when it started.
    fn starts(&self) -> Vec<String> {
        fs::read_to_string(self.root.join("fake-loop-starts"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// The pids of the fake loop's starts, in order.
    fn start_pids(&self) -> Vec<u32> {
        self.starts()
            .iter()
            .filter_map(|line| line.split_whitespace().next()?.parse().ok())
            .collect()
    }
}

/// A registry with no features.
fn no_features() -> Vec<Box<dyn Feature>> {
    Vec::new()
}

/// The path of the crate's committed fake loop.
fn fake_loop() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("fake-loop")
        .join("run.sh")
}

/// Writes one file under a root, creating its folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("the file has a folder"))
        .expect("the file's folder is created");
    fs::write(path, text).expect("the file is written");
}

/// Reads the service's log, or nothing when it does not exist yet.
fn read_log(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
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

/// Waits for a process to be gone.
fn wait_for_gone(pid: u32) {
    wait_for("the loop's process goes", || {
        !Path::new(&format!("/proc/{pid}")).exists()
    });
}

/// A supervisor running on its own thread, which a test always ends through
/// the service record.
struct Supervisor {
    /// The project's watch state folder.
    dir: PathBuf,
    /// This process's pid, which the supervisor's record names.
    pid: u32,
    /// The run's result, sent when the thread ends.
    result: Option<mpsc::Receiver<Result<Output, FeatureError>>>,
    /// The thread running the supervisor.
    handle: Option<JoinHandle<()>>,
}

impl Supervisor {
    /// Starts the supervisor mode on its own thread.
    fn start(feature: WatchFeature, root: &Path, dir: &Path) -> Self {
        let (sender, receiver) = mpsc::channel();
        let root = root.to_path_buf();
        let handle = std::thread::spawn(move || {
            let result = feature.run(&Invocation::new(
                root,
                "watch",
                vec!["--supervisor".to_owned()],
            ));
            let _ = sender.send(result);
        });
        Self {
            dir: dir.to_path_buf(),
            pid: std::process::id(),
            result: Some(receiver),
            handle: Some(handle),
        }
    }

    /// Removes the service record this process wrote, when it is still there.
    fn remove_record(&self) {
        if record_names_pid(&self.dir, "service", self.pid) {
            let _ = fs::remove_file(self.dir.join("service.json"));
        }
    }

    /// Removes the record, waits for the run and gives its result and how long
    /// the wait took.
    fn finish(mut self) -> (Result<Output, FeatureError>, Duration) {
        let started = Instant::now();
        self.remove_record();
        let result = self.receive();
        (result, started.elapsed())
    }

    /// Waits for the run without changing its record.
    fn await_result(mut self) -> Result<Output, FeatureError> {
        self.receive()
    }

    /// Receives the run's result and joins its thread.
    fn receive(&mut self) -> Result<Output, FeatureError> {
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

/// Proves a new build restarts the loop at once, and the record ends the
/// supervisor and its loop.
///
/// Covers: rust-watch/supervisor-restarts-at-once-for-a-new-build
#[test]
fn supervisor_restarts_at_once_for_a_new_build() {
    let case = Case::new("new-build", "build");
    let supervisor = Supervisor::start(case.feature(), &case.root, &case.dir);
    wait_for("three loop starts", || case.starts().len() >= 3);
    for line in case.starts() {
        assert!(line.ends_with(" watch --worker"), "{line}");
    }
    assert!(record_names_pid(&case.dir, "service", std::process::id()));
    wait_for("two new-build lines", || {
        read_log(&case.log())
            .lines()
            .filter(|line| line.ends_with(" new osq build; restarting the loop"))
            .count()
            >= 2
    });
    let third = case.start_pids()[2];
    let (result, elapsed) = supervisor.finish();
    let output = result.expect("the supervisor returns");
    assert_eq!(output, Output::text(""));
    assert!(
        elapsed < Duration::from_secs(3),
        "the supervisor ends within 3 seconds, took {elapsed:?}"
    );
    wait_for_gone(third);
}

/// Proves a crash doubles the restart delay, and the record ends the
/// supervisor while its wait still has time to go.
///
/// Covers: rust-watch/supervisor-backs-off-after-a-crash
#[test]
fn supervisor_backs_off_after_a_crash() {
    let case = Case::new("crash", "crash");
    write(
        &case.root,
        "osq.toml",
        "[watch]\nrestartDelaySeconds = 1\nrestartMaxDelaySeconds = 2\n",
    );
    let supervisor = Supervisor::start(case.feature(), &case.root, &case.dir);
    wait_for("the first restart line", || {
        read_log(&case.log())
            .lines()
            .any(|line| line.ends_with(" loop exited with 1; restarting in 1s"))
    });
    std::thread::sleep(FIRST_WAIT);
    assert_eq!(
        case.starts().len(),
        1,
        "the first restart still waits its delay"
    );
    wait_for("a second loop start", || case.starts().len() >= 2);
    wait_for("the second restart line", || {
        read_log(&case.log())
            .lines()
            .any(|line| line.ends_with(" loop exited with 1; restarting in 2s"))
    });
    let (result, elapsed) = supervisor.finish();
    let output = result.expect("the supervisor returns");
    assert_eq!(output, Output::text(""));
    assert!(
        elapsed < Duration::from_secs(1),
        "the supervisor ends within 1 second, took {elapsed:?}"
    );
}

/// Proves the loop's own output reaches the log and that it runs in the root.
///
/// Covers: rust-watch/loop-output-goes-to-the-log
#[test]
fn loop_output_goes_to_the_log() {
    let case = Case::new("stay", "stay");
    let supervisor = Supervisor::start(case.feature(), &case.root, &case.dir);
    wait_for("the loop's own line", || {
        read_log(&case.log())
            .lines()
            .any(|line| line == "loop says hello")
    });
    assert!(
        case.root.join("fake-loop-starts").is_file(),
        "the fake loop ran in the project root"
    );
    let (result, _) = supervisor.finish();
    let output = result.expect("the supervisor returns");
    assert_eq!(output, Output::text(""));
}

/// Proves a loop that cannot start is logged as such and the record still
/// ends the supervisor.
///
/// Covers: rust-watch/loop-that-cannot-start
#[test]
fn loop_that_cannot_start() {
    let case = Case::new("cannot-start", "stay");
    write(&case.root, "osq.toml", "[watch]\nrestartDelaySeconds = 1\n");
    let missing = case.root.join("missing-osq");
    let feature = WatchFeature::new(no_features)
        .with_home(&case.home)
        .with_program(&missing);
    let supervisor = Supervisor::start(feature, &case.root, &case.dir);
    wait_for("the first restart line", || {
        read_log(&case.log()).lines().next().is_some_and(|line| {
            line.contains(" loop could not start: ") && line.ends_with("; restarting in 1s")
        })
    });
    let (result, _) = supervisor.finish();
    let output = result.expect("the supervisor returns");
    assert_eq!(output, Output::text(""));
}

/// Proves a record another process wrote ends the supervisor and its loop, and
/// is left in place.
///
/// Covers: rust-watch/replaced-record-ends-the-supervisor
#[test]
fn replaced_record_ends_the_supervisor() {
    let case = Case::new("replaced", "stay");
    let supervisor = Supervisor::start(case.feature(), &case.root, &case.dir);
    wait_for("the service record", || {
        record_names_pid(&case.dir, "service", std::process::id())
    });
    wait_for("the loop's start", || !case.starts().is_empty());
    let pid = case.start_pids()[0];
    write_service_record(&case.dir, 1, NOW_MS, &case.log()).expect("the other record is written");
    let started = Instant::now();
    let output = supervisor.await_result().expect("the supervisor returns");
    assert_eq!(output, Output::text(""));
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "the supervisor ends within 3 seconds"
    );
    assert!(record_names_pid(&case.dir, "service", 1));
    wait_for_gone(pid);
}
