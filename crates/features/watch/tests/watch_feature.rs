//! Proves the watch feature's command, its argument errors, its project check
//! and its refusal of a live record.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use osq_core::{Access, Command, CommandGroup, Feature, FeatureError, Invocation, Output};
use osq_feature_watch::{WatchFeature, write_service_record, write_watcher_record};
use osq_kernel_storage::{WatcherMode, watch_state_dir};

/// The fixed time the records name.
const NOW_MS: i64 = 1_793_872_800_000;

/// The longest a run that should refuse immediately may take.
const LIMIT: Duration = Duration::from_secs(5);

/// A fresh scratch case: a project folder, a home folder and a program file.
struct Case {
    /// The project root the feature runs on.
    root: PathBuf,
    /// The home folder the records live under.
    home: PathBuf,
    /// A scratch program the feature reads.
    program: PathBuf,
}

impl Case {
    /// Creates an empty case named for its test and row.
    fn new(name: &str) -> Self {
        let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("watch_feature")
            .join(name);
        let _ = fs::remove_dir_all(&base);
        let root = base.join("project");
        let home = base.join("home");
        fs::create_dir_all(&root).expect("the project folder is created");
        fs::create_dir_all(&home).expect("the home folder is created");
        let program = base.join("osq");
        fs::write(&program, "one").expect("the program is written");
        Self {
            root,
            home,
            program,
        }
    }

    /// The feature, with this case's home and program.
    fn feature(&self) -> WatchFeature {
        WatchFeature::new(no_features)
            .with_home(&self.home)
            .with_program(&self.program)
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

/// Runs `watch` with the given arguments.
fn run(case: &Case, arguments: &[&str]) -> Result<Output, FeatureError> {
    let args = arguments
        .iter()
        .map(|argument| (*argument).to_owned())
        .collect();
    case.feature()
        .run(&Invocation::new(&case.root, "watch", args))
}

/// Runs `watch` on its own thread, failing the test instead of hanging when
/// it does not end.
fn run_bounded(case: &Case, arguments: &[&str]) -> Result<Output, FeatureError> {
    let feature = case.feature();
    let root = case.root.clone();
    let args: Vec<String> = arguments
        .iter()
        .map(|argument| (*argument).to_owned())
        .collect();
    let (sender, receiver) = mpsc::channel();
    let handle = std::thread::spawn(move || {
        let result = feature.run(&Invocation::new(root, "watch", args));
        let _ = sender.send(result);
    });
    let result = receiver
        .recv_timeout(LIMIT)
        .unwrap_or_else(|error| panic!("the watch run ends before the limit: {error}"));
    handle.join().expect("the watch thread ends");
    result
}

/// Proves the feature's name and its one command.
///
/// Covers: rust-watch/watch-feature-commands
#[test]
fn watch_feature_commands() {
    let feature = WatchFeature::new(no_features);
    assert_eq!(feature.name(), "watch");
    assert_eq!(
        feature.commands(),
        vec![
            Command::new(
                "watch",
                "run the loop that runs approved changes",
                "[--background | --stop]",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_option("--background", "run the loop as a background service")
            .with_option("--stop", "stop the background service"),
            Command::new(
                "server",
                "run the dashboard for other machines, and the loop, in the background",
                "start | stop",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_argument("start", "start the server, and the loop when none runs")
            .with_argument("stop", "stop the server and the background loop")
            .with_access(Access::Local)
        ]
    );
}

/// Proves every refused argument list, before any file is read or written.
///
/// Covers: rust-watch/watch-argument-errors
#[test]
fn watch_argument_errors() {
    let rows: [&[&str]; 5] = [
        &["--once"],
        &["--background", "--stop"],
        &["--stop", "--stop"],
        &["--worker", "--background"],
        &["x"],
    ];
    for (index, arguments) in rows.iter().enumerate() {
        let case = Case::new(&format!("argument-errors-{index}"));
        let error = run(&case, arguments).expect_err("the arguments are refused");
        assert_eq!(
            error.to_string(),
            "usage of watch: expected [--background | --stop]",
            "{arguments:?}"
        );
        assert_eq!(entries(&case.root), Vec::<String>::new(), "{arguments:?}");
        assert_eq!(entries(&case.home), Vec::<String>::new(), "{arguments:?}");
    }
}

/// Proves the project check comes before any write, and a refused config
/// comes before the project check.
///
/// Covers: rust-watch/watch-on-a-folder-that-is-no-project
#[test]
fn watch_on_a_folder_that_is_no_project() {
    let rows = [
        ("empty", &[][..], "project"),
        ("worker", &["--worker"][..], "project"),
        ("supervisor", &["--supervisor"][..], "project"),
        ("background", &["--background"][..], "project"),
        ("config", &[][..], "config"),
    ];
    for (name, arguments, kind) in rows {
        let case = Case::new(&format!("no-project-{name}"));
        let expected = match kind {
            "config" => {
                write(
                    &case.root,
                    "openspec/changes/001-a/tasks/1.md",
                    "---\ntitle: t\n---\n",
                );
                write(&case.root, "osq.toml", "maxConcurrency = 0\n");
                "watch failed: maxConcurrency must be a positive integer".to_owned()
            }
            _ => format!(
                "watch failed: no openspec folder in {}; run osq init first",
                case.root.display()
            ),
        };
        let error = run(&case, arguments).expect_err("the folder is refused");
        assert_eq!(error.to_string(), expected, "{name}");
        assert_eq!(entries(&case.home), Vec::<String>::new(), "{name}");
    }
}

/// Proves a live service or watcher record refuses the loop, and nothing is
/// written.
///
/// Covers: rust-watch/loop-refused-while-a-record-is-live
#[test]
fn loop_refused_while_a_record_is_live() {
    let pid = std::process::id();
    let rows = ["service", "watcher", "both"];
    for row in rows {
        let case = Case::new(&format!("refused-{row}"));
        write(
            &case.root,
            "openspec/changes/001-a/tasks/1.md",
            "---\ntitle: t\n---\n",
        );
        write(&case.root, "osq.toml", "[watch]\npollSeconds = 1\n");
        let dir = watch_state_dir(&case.root, &case.home);
        if row == "service" || row == "both" {
            write_service_record(&dir, pid, NOW_MS, Path::new("/l/watch.log"))
                .expect("the service record is written");
        }
        if row == "watcher" || row == "both" {
            write_watcher_record(&dir, pid, WatcherMode::Terminal, NOW_MS)
                .expect("the watcher record is written");
        }
        let watcher_before = fs::read_to_string(dir.join("watcher.json")).ok();
        let expected = if row == "watcher" {
            format!("watch failed: osq watch is already running in a terminal (pid {pid})")
        } else {
            format!(
                "watch failed: osq watch is already running in the background (pid {pid}). Log: /l/watch.log. Stop it with osq watch --stop"
            )
        };
        let error = run_bounded(&case, &[]).expect_err("the live record refuses the loop");
        assert_eq!(error.to_string(), expected, "{row}");
        assert_eq!(
            fs::read_to_string(dir.join("watcher.json")).ok(),
            watcher_before,
            "{row}: the watcher record is unchanged"
        );
        assert!(!dir.join("watch.log").exists(), "{row}: no log is written");
    }
}
