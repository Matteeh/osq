//! Proves the watch loop stops for a new build, stops when its supervisor is
//! gone, logs its passes and leaves another record alone.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use osq_core::{Command, Feature, FeatureError, Invocation, Output};
use osq_feature_watch::{
    WatchFeature, record_names_pid, write_service_record, write_watcher_record,
};
use osq_kernel_loop::Registry;
use osq_kernel_storage::{WatcherMode, read_watch_state, watch_state_dir};

/// The fixed time the records name.
const NOW_MS: i64 = 1_793_872_800_000;

/// The longest a scenario waits for the run.
const LIMIT: Duration = Duration::from_secs(10);

/// The longest a file or record waits to appear or change.
const WAIT: Duration = Duration::from_secs(3);

/// A fresh project with `openspec/changes/`, its watch config, a home and a
/// program file.
struct Case {
    /// The project root.
    root: PathBuf,
    /// The home folder the records live under.
    home: PathBuf,
    /// The scratch program the loop reads for a new build.
    program: PathBuf,
    /// The project's watch state folder.
    dir: PathBuf,
}

impl Case {
    /// Creates a fresh project case named for its test.
    fn new(name: &str) -> Self {
        let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("watch_loop")
            .join(name);
        let _ = fs::remove_dir_all(&base);
        let root = base.join("project");
        let home = base.join("home");
        fs::create_dir_all(root.join("openspec").join("changes"))
            .expect("the project's changes folder is created");
        fs::create_dir_all(&home).expect("the home folder is created");
        let program = base.join("osq");
        fs::write(&program, "one").expect("the program is written");
        write(&root, "osq.toml", "[watch]\npollSeconds = 1\n");
        let dir = watch_state_dir(&root, &home);
        Self {
            root,
            home,
            program,
            dir,
        }
    }

    /// The feature, with this case's home and program.
    fn feature(&self, registry: Registry) -> WatchFeature {
        WatchFeature::new(registry)
            .with_home(&self.home)
            .with_program(&self.program)
    }

    /// The service's log.
    fn log(&self) -> PathBuf {
        self.dir.join("watch.log")
    }

    /// The live watcher record, if any.
    fn watcher(&self) -> Option<osq_kernel_storage::WatcherRecord> {
        read_watch_state(&self.root, &self.home).watcher
    }
}

/// A registry with no features.
fn no_features() -> Vec<Box<dyn Feature>> {
    Vec::new()
}

/// Writes one file under a root, creating its folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("the file has a folder"))
        .expect("the file's folder is created");
    fs::write(path, text).expect("the file is written");
}

/// Writes an approved change with one task.
fn approved_change(root: &Path, folder: &str) {
    write(
        root,
        &format!("openspec/changes/{folder}/tasks/1.md"),
        "---\ntitle: \"Task 1\"\nscope: []\n---\n",
    );
    write(
        root,
        &format!("openspec/changes/{folder}/.run/approved"),
        "",
    );
}

/// The change folder whose name starts with a change id.
fn change_folder(root: &Path, id: &str) -> PathBuf {
    fs::read_dir(root.join("openspec").join("changes"))
        .expect("the changes folder is read")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(id))
        })
        .expect("the change folder exists")
}

/// A `run` feature that marks its task done.
struct RunFeature;

impl Feature for RunFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "run"
    }

    /// The `run` command.
    fn commands(&self) -> Vec<Command> {
        vec![Command::new("run", "runs a task", "")]
    }

    /// Marks the change's task done.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let id = invocation.args.first().map_or("", String::as_str);
        let task = invocation.args.get(1).map_or("", String::as_str);
        let change = change_folder(&invocation.root, id);
        write(&change, &format!(".run/done/{task}"), "");
        Ok(Output::text(""))
    }
}

/// The registry of the feature that runs tasks.
fn run_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(RunFeature)]
}

/// Runs `watch` on its own thread, runs `action` while it runs, and gives the
/// result without hanging the test.
fn run_bounded(
    feature: WatchFeature,
    root: &Path,
    args: &[&str],
    action: impl FnOnce(),
) -> (Result<Output, FeatureError>, Duration) {
    let (sender, receiver) = mpsc::channel();
    let root = root.to_path_buf();
    let args: Vec<String> = args.iter().map(|argument| (*argument).to_owned()).collect();
    let handle = std::thread::spawn(move || {
        let result = feature.run(&Invocation::new(root, "watch", args));
        let _ = sender.send(result);
    });
    let started = Instant::now();
    action();
    let result = receiver
        .recv_timeout(LIMIT)
        .unwrap_or_else(|error| panic!("the watch run ends before the limit: {error}"));
    let elapsed = started.elapsed();
    handle.join().expect("the watch thread ends");
    (result, elapsed)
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

/// Reads the service's log, or nothing when it does not exist yet.
fn read_log(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// Asserts a line starts with a fixed-form timestamp and a space.
fn assert_fixed_stamp(line: &str) {
    let stamp = line.split_once(' ').map_or("", |(stamp, _)| stamp);
    assert_eq!(stamp.len(), 24, "{line}");
    let bytes = stamp.as_bytes();
    assert_eq!(bytes[4], b'-', "{line}");
    assert_eq!(bytes[7], b'-', "{line}");
    assert_eq!(bytes[10], b'T', "{line}");
    assert_eq!(bytes[13], b':', "{line}");
    assert_eq!(bytes[16], b':', "{line}");
    assert_eq!(bytes[19], b'.', "{line}");
    assert_eq!(bytes[23], b'Z', "{line}");
}

/// Proves a loop in a terminal and a worker stop for a new build with code
/// 75, and remove their own watcher record.
///
/// Covers: rust-watch/loop-stops-for-a-new-build
#[test]
fn loop_stops_for_a_new_build() {
    let rows: [(&str, &[&str], WatcherMode); 2] = [
        ("terminal", &[], WatcherMode::Terminal),
        ("worker", &["--worker"], WatcherMode::Background),
    ];
    let pid = std::process::id();
    for (name, arguments, mode) in rows {
        let case = Case::new(&format!("build-{name}"));
        if name == "worker" {
            write_service_record(&case.dir, pid, NOW_MS, &case.log())
                .expect("the service record is written");
        }
        let feature = case.feature(no_features);
        let (result, elapsed) = run_bounded(feature, &case.root, arguments, || {
            wait_for("the watcher record", || case.watcher().is_some());
            let watcher = case.watcher().expect("the watcher record is live");
            assert_eq!(watcher.pid, u64::from(pid), "{name}");
            assert_eq!(watcher.mode, mode, "{name}");
            if name == "worker" {
                // A live service record keeps the worker running until the
                // build changes, so it must not stop on its first pass.
                std::thread::sleep(Duration::from_millis(300));
                assert!(case.watcher().is_some(), "{name}: the worker still runs");
            }
            fs::write(&case.program, "three").expect("the program is rewritten");
        });
        let output = result.expect("the loop returns");
        assert_eq!(output.code, 75, "{name}");
        assert_eq!(
            output.text, "osq watch stops: a new osq build replaced the running one\n",
            "{name}"
        );
        assert!(elapsed < LIMIT, "{name}: the loop stops in time");
        assert!(!case.dir.join("watcher.json").exists(), "{name}");
        let log = read_log(&case.log());
        assert!(
            log.lines()
                .last()
                .is_some_and(|line| line.ends_with(" new osq build; the loop stops")),
            "{name}: {log}"
        );
    }
}

/// Proves a worker with no service record stops and removes its record.
///
/// Covers: rust-watch/worker-without-a-supervisor-stops
#[test]
fn worker_without_a_supervisor_stops() {
    let case = Case::new("worker-without-supervisor");
    let feature = case.feature(no_features);
    let (result, elapsed) = run_bounded(feature, &case.root, &["--worker"], || {});
    let output = result.expect("the worker returns");
    assert_eq!(output.code, 0);
    assert_eq!(output.text, "osq watch stops: its supervisor is gone\n");
    assert!(elapsed < LIMIT, "the worker stops in time");
    assert!(!case.dir.join("watcher.json").exists());
}

/// Proves a loop logs its pass's start and finish lines, timestamped, before
/// it stops for a new build.
///
/// Covers: rust-watch/loop-logs-its-passes
#[test]
fn loop_logs_its_passes() {
    let case = Case::new("logs-passes");
    approved_change(&case.root, "001-a");
    let feature = case.feature(run_registry);
    let (result, _) = run_bounded(feature, &case.root, &[], || {
        wait_for("a finished lane", || {
            read_log(&case.log())
                .lines()
                .any(|line| line.ends_with(" lane finished: 001-a"))
        });
        fs::write(&case.program, "three").expect("the program is rewritten");
    });
    let output = result.expect("the loop returns");
    assert_eq!(output.code, 75);

    let log = read_log(&case.log());
    let lines: Vec<&str> = log.lines().collect();
    let started = lines
        .iter()
        .position(|line| line.ends_with(" started: 001-a"))
        .expect("the log starts the change");
    let finished = lines
        .iter()
        .position(|line| line.ends_with(" lane finished: 001-a"))
        .expect("the log finishes the lane");
    assert!(started < finished, "{log}");
    for line in lines {
        assert_fixed_stamp(line);
    }
}

/// Proves a loop leaves a watcher record that another pid wrote.
///
/// Covers: rust-watch/another-record-is-not-removed
#[test]
fn another_record_is_not_removed() {
    let case = Case::new("another-record");
    let feature = case.feature(no_features);
    let (result, _) = run_bounded(feature, &case.root, &[], || {
        wait_for("the watcher record", || case.watcher().is_some());
        write_watcher_record(&case.dir, 1, WatcherMode::Terminal, NOW_MS)
            .expect("the other record is written");
        fs::write(&case.program, "three").expect("the program is rewritten");
    });
    let output = result.expect("the loop returns");
    assert_eq!(output.code, 75);
    assert!(record_names_pid(&case.dir, "watcher", 1));
}
