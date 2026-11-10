//! Pi stall tests: a silent pi is stopped and its exit names the stall.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

use osq_core::event::Event;
use osq_kernel_harnesses::{PiHarness, PiSettings, read_process_record};
use osq_kernel_runners::{Harness, HarnessExit, Role, StartError, StartRequest};

/// The prompt every start gives pi.
const PROMPT: &str = "Do task 1.";

/// The grace every fake start gives the process runner.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// The longest a start may take before the test calls the harness stuck.
const ROW_LIMIT: Duration = Duration::from_secs(5);

/// The stall the scenario watches.
const STALL: Duration = Duration::from_secs(1);

/// What one fake start produced.
struct Started {
    /// The start's result.
    result: Result<HarnessExit, StartError>,
    /// The events the harness gave, in order.
    events: Vec<Event>,
    /// How long the start took.
    elapsed: Duration,
}

/// A counter that keeps each start's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("pi_stall")
        .join(format!("{name}-{number}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// The settings every fake start uses.
fn settings() -> PiSettings {
    PiSettings {
        provider: Some("deepseek".to_owned()),
        model: Some("m-settings".to_owned()),
        thinking: Some("high".to_owned()),
    }
}

/// Builds one start request with exactly the fake's mode.
fn request(
    folder: &Path,
    mode: &str,
    stall: Option<Duration>,
    record: Option<PathBuf>,
) -> StartRequest {
    let env = [("FAKE_PI_MODE".to_owned(), mode.to_owned())]
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    StartRequest {
        role: Role::Executor,
        harness: "pi".to_owned(),
        model: Some("m-role".to_owned()),
        prompt: PROMPT.to_owned(),
        cwd: folder.to_path_buf(),
        env,
        timeout: None,
        stall,
        record,
        output: None,
        adopt: false,
    }
}

/// Runs one fake start in a fresh folder with the given stall and record.
fn start(mode: &str, stall: Option<Duration>, record: Option<PathBuf>) -> Started {
    let folder = temporary_folder(mode);
    let bin = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-pi/run.sh");
    let mut harness = PiHarness::new(bin.to_string_lossy().into_owned(), settings(), KILL_GRACE);
    let mut events = Vec::new();
    let started = Instant::now();
    let result = harness.start(&request(&folder, mode, stall, record), &mut |event| {
        events.push(event);
    });
    Started {
        result,
        events,
        elapsed: started.elapsed(),
    }
}

/// Covers: rust-harnesses/stalled-pi
#[test]
fn stalled_pi() {
    let started = start("hang", Some(STALL), None);
    let exit = match started.result {
        Ok(exit) => exit,
        Err(error) => panic!("the stalled start failed with {}", error.message),
    };
    assert!(exit.timed_out, "a stalled exit is timed out");
    assert!(exit.stalled, "the exit is stalled");
    assert_eq!(
        Some("stalled: no output for 1 seconds".to_owned()),
        exit.error
    );
    assert!(
        started.elapsed < ROW_LIMIT,
        "the stalled start took {:?}",
        started.elapsed
    );
    assert!(started.events.is_empty(), "the hang gives no events");
}

/// Covers: rust-harnesses/stalled-pi
#[test]
fn every_other_exit_is_not_stalled() {
    for mode in ["settle", "fail"] {
        let started = start(mode, Some(STALL), None);
        let exit = match started.result {
            Ok(exit) => exit,
            Err(error) => panic!("the {mode} start failed with {}", error.message),
        };
        assert!(!exit.stalled, "the {mode} exit is not stalled");
        assert!(!exit.timed_out, "the {mode} exit is not timed out");
    }
}

/// Covers: rust-harnesses/record-while-running
#[test]
fn start_records_the_process_where_asked() {
    let folder = temporary_folder("record");
    let record_path = folder.join("running").join("1.process.json");
    let reader_path = record_path.clone();
    let reader = std::thread::spawn(move || {
        let started = Instant::now();
        loop {
            if let Some(record) = read_process_record(&reader_path) {
                assert_eq!(record.pid, record.pgid, "the record names the group");
                return;
            }
            assert!(
                started.elapsed() < ROW_LIMIT,
                "the harness wrote no process record"
            );
            sleep(Duration::from_millis(10));
        }
    });
    let started = start("hang", Some(STALL), Some(record_path.clone()));
    reader.join().expect("the record reader finishes");
    assert!(started.result.is_ok(), "the recorded start returns an exit");
    assert!(!record_path.exists(), "the record is removed after the run");
}
