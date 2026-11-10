//! Pi output-file tests: a detached pi writes files, and adoption reads them.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

use osq_core::event::Event;
use osq_kernel_config::Config;
use osq_kernel_harnesses::{PiHarness, PiSettings, PiStreamState, pi_line_events};
use osq_kernel_runners::{Harness, HarnessExit, Role, StartError, StartRequest};

/// The prompt every start gives pi.
const PROMPT: &str = "Do task 1.";

/// The grace every fake start gives the process runner.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// The poll a harness built from config reads under test.
const CONFIGURED_POLL: Duration = Duration::from_millis(1234);

/// The default poll a harness built by `new` holds.
const DEFAULT_POLL: Duration = Duration::from_millis(200);

/// One row of the "Pi writes to files" table.
struct Row {
    /// The row's fake mode.
    mode: &'static str,
    /// Everything the fake writes to stdout.
    stdout: &'static str,
}

/// The rows of the "Pi writes to files" table, in table order.
const ROWS: &[Row] = &[
    Row {
        mode: "settle",
        stdout: "{\"type\":\"tool_execution_start\",\"toolCallId\":\"c1\",\"toolName\":\"write\",\"args\":{\"path\":\"notes.md\"}}\n{\"type\":\"tool_execution_end\",\"toolCallId\":\"c1\",\"toolName\":\"write\",\"isError\":false}\n{\"type\":\"message_end\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"done\"}]}}\n{\"type\":\"agent_settled\"}\n",
    },
    Row {
        mode: "settled-with-stderr",
        stdout: "{\"type\":\"agent_settled\"}\n",
    },
    Row {
        mode: "missing-key",
        stdout: "",
    },
    Row {
        mode: "fail",
        stdout: "",
    },
];

/// One row of the "Adoption needs files and a record" table.
struct AdoptionRow {
    /// The row's `output`, present when the row names one.
    output: bool,
    /// The row's `record`, present when the row names one.
    record: bool,
}

/// The rows of the "Adoption needs files and a record" table, in table order.
const ADOPTION_ROWS: &[AdoptionRow] = &[
    AdoptionRow {
        output: false,
        record: true,
    },
    AdoptionRow {
        output: true,
        record: false,
    },
];

/// A counter that keeps each test's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("pi_output")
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

/// The committed fake pi's absolute path.
fn fake_pi() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/fake-pi/run.sh")
        .to_string_lossy()
        .into_owned()
}

/// Builds one start request with exactly the fake's mode.
fn request(
    folder: &Path,
    mode: &str,
    output: Option<PathBuf>,
    record: Option<PathBuf>,
    adopt: bool,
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
        stall: None,
        record,
        output,
        adopt,
    }
}

/// Runs one start and gives its events and result.
fn start(
    harness: &mut PiHarness,
    request: &StartRequest,
) -> (Vec<Event>, Result<HarnessExit, StartError>) {
    let mut events = Vec::new();
    let result = harness.start(request, &mut |event| events.push(event));
    (events, result)
}

/// Covers: rust-harnesses/pi-writes-to-files
#[test]
fn pi_writes_to_files() {
    for row in ROWS {
        let piped_folder = temporary_folder(&format!("{}-piped", row.mode));
        let mut piped = PiHarness::new(fake_pi(), settings(), KILL_GRACE);
        let (piped_events, piped_result) = start(
            &mut piped,
            &request(&piped_folder, row.mode, None, None, false),
        );

        let output_folder = temporary_folder(&format!("{}-output", row.mode));
        let output = output_folder.join("out").join("1");
        let mut detached = PiHarness::new(fake_pi(), settings(), KILL_GRACE);
        let (detached_events, detached_result) = start(
            &mut detached,
            &request(&output_folder, row.mode, Some(output.clone()), None, false),
        );

        assert_eq!(piped_events, detached_events, "row {}", row.mode);
        assert_eq!(piped_result, detached_result, "row {}", row.mode);
        assert_eq!(
            row.stdout,
            fs::read_to_string(stdout_path(&output)).expect("the output file is readable"),
            "row {}",
            row.mode
        );
    }
}

/// Covers: rust-harnesses/pi-writes-to-files
#[test]
fn harnesses_hold_their_output_poll() {
    let mut config = Config::default();
    config.timeouts.output_poll = CONFIGURED_POLL;
    config.pi.bin = Some("/custom/pi".to_owned());
    let configured = PiHarness::from_config(&config, &BTreeMap::new());
    assert!(
        format!("{configured:?}").contains("output_poll: 1.234s"),
        "the configured harness polls with {CONFIGURED_POLL:?}: {configured:?}"
    );

    let fresh = PiHarness::new("pi".to_owned(), PiSettings::default(), KILL_GRACE);
    assert!(
        format!("{fresh:?}").contains("output_poll: 200ms"),
        "the new harness polls with {DEFAULT_POLL:?}: {fresh:?}"
    );
}

/// Covers: rust-harnesses/adopted-pi-reads-the-files
#[test]
fn adopted_pi_reads_the_files() {
    let folder = temporary_folder("adopted");
    let output = folder.join("out").join("1");
    fs::create_dir_all(output.parent().expect("the output has a parent folder"))
        .expect("the output folder is created");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pi/pi-run.jsonl");
    let stdout = stdout_path(&output);
    fs::copy(&fixture, &stdout).expect("the captured stream is copied");
    fs::write(output.with_extension("exit"), "0\n").expect("the exit file is written");
    let record = folder.join("running").join("1.process.json");
    fs::create_dir_all(record.parent().expect("the record has a parent folder"))
        .expect("the running folder is created");
    let pid = exited_pid();
    fs::write(
        &record,
        format!("{{\"pid\":{pid},\"pgid\":{pid},\"startTicks\":null}}\n"),
    )
    .expect("the process record is written");

    let mut harness = PiHarness::new("no-such-osq-program".to_owned(), settings(), KILL_GRACE);
    let (events, result) = start(
        &mut harness,
        &request(
            &folder,
            "never-started",
            Some(output.clone()),
            Some(record.clone()),
            true,
        ),
    );
    let lines = fs::read_to_string(&stdout).expect("the copied stream is readable");
    let project_root = folder.to_string_lossy().into_owned();
    let mut state = PiStreamState::default();
    let expected: Vec<Event> = lines
        .lines()
        .flat_map(|line| pi_line_events(line, &project_root, &mut state))
        .collect();
    assert_eq!(
        expected, events,
        "the adopted start gives every line's events"
    );
    assert_eq!(
        Ok(HarnessExit {
            exit_code: 0,
            timed_out: false,
            stalled: false,
            error: None,
        }),
        result
    );
    assert!(!record.exists(), "the adopted record is removed");
}

/// Covers: rust-harnesses/adoption-needs-files-and-a-record
#[test]
fn adoption_needs_files_and_a_record() {
    for row in ADOPTION_ROWS {
        let folder = temporary_folder("adoption-error");
        let output = row.output.then(|| folder.join("out").join("1"));
        let record = row
            .record
            .then(|| folder.join("running").join("1.process.json"));
        let mut harness = PiHarness::new("pi".to_owned(), settings(), KILL_GRACE);
        let (events, result) = start(
            &mut harness,
            &request(&folder, "never-started", output, record, true),
        );
        let error = result.expect_err("an adopted start without files and a record fails");
        assert_eq!(
            "cannot adopt without output files and a process record",
            error.message
        );
        assert!(events.is_empty(), "the refused start gives no event");
    }
}

/// Covers: rust-harnesses/adopted-pi-reads-the-files
#[test]
fn adopted_settle_stops_a_live_group() {
    let folder = temporary_folder("adopted-live");
    let output = folder.join("out").join("1");
    fs::create_dir_all(output.parent().expect("the output has a parent folder"))
        .expect("the output folder is created");
    let stdout = File::create(stdout_path(&output)).expect("the stdout file is created");
    let mut child = Command::new("/bin/sh")
        .args([
            "-c",
            "printf '%s\\n' '{\"type\":\"agent_settled\"}'; trap '' TERM; i=0; while [ \"$i\" -lt 50 ]; do sleep 0.1; i=$((i+1)); done",
        ])
        .current_dir(&folder)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .expect("the live pi starts");
    let record = folder.join("running").join("1.process.json");
    write_record(&record, child.id(), child.id(), "null");

    let mut harness = PiHarness::new("no-such-osq-program".to_owned(), settings(), KILL_GRACE);
    let started = Instant::now();
    let (events, result) = start(
        &mut harness,
        &request(
            &folder,
            "never-started",
            Some(output),
            Some(record.clone()),
            true,
        ),
    );
    let elapsed = started.elapsed();
    assert_eq!(
        Ok(HarnessExit {
            exit_code: 0,
            timed_out: false,
            stalled: false,
            error: None,
        }),
        result
    );
    assert!(events.is_empty(), "the settled stream gives no event");
    assert!(
        elapsed < Duration::from_secs(2),
        "the settled group was stopped in {elapsed:?}"
    );
    assert!(!record.exists(), "the adopted record is removed");
    child.wait().expect("the stopped pi exits");
}

/// Covers: rust-harnesses/adopted-pi-reads-the-files
#[test]
fn an_ended_record_s_group_is_not_signalled() {
    let folder = temporary_folder("ended-record");
    let output = folder.join("out").join("1");
    fs::create_dir_all(output.parent().expect("the output has a parent folder"))
        .expect("the output folder is created");
    fs::write(stdout_path(&output), "{\"type\":\"agent_settled\"}\n")
        .expect("the stream is written");
    fs::write(output.with_extension("exit"), "0\n").expect("the exit file is written");
    let record = folder.join("running").join("1.process.json");
    let mut canary = Command::new("/bin/sh")
        .args(["-c", "exec sleep 3"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .expect("the canary starts");
    write_record(&record, exited_pid(), canary.id(), "null");

    let mut harness = PiHarness::new("no-such-osq-program".to_owned(), settings(), KILL_GRACE);
    let (_events, result) = start(
        &mut harness,
        &request(
            &folder,
            "never-started",
            Some(output),
            Some(record.clone()),
            true,
        ),
    );
    assert!(result.is_ok(), "the ended program is read from its files");
    sleep(KILL_GRACE * 3);
    assert_eq!(
        None,
        canary.try_wait().expect("the canary is checked"),
        "an ended record's group is never signalled"
    );
    canary.kill().expect("the canary is stopped");
    canary.wait().expect("the canary exits");
}

/// Writes a process record naming `pid` and `pgid`.
fn write_record(record: &Path, process: u32, group: u32, start_ticks: &str) {
    fs::create_dir_all(record.parent().expect("the record has a parent folder"))
        .expect("the running folder is created");
    fs::write(
        record,
        format!("{{\"pid\":{process},\"pgid\":{group},\"startTicks\":{start_ticks}}}\n"),
    )
    .expect("the process record is written");
}

/// Gives the stdout file `ProcessFiles::at` builds from one stem.
fn stdout_path(stem: &Path) -> PathBuf {
    let mut text = stem.as_os_str().to_os_string();
    text.push(".jsonl");
    PathBuf::from(text)
}

/// Runs one shell that exits at once and gives its now-ended process id.
fn exited_pid() -> u32 {
    let mut child = Command::new("/bin/sh")
        .args(["-c", "exit 0"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the shell starts");
    let pid = child.id();
    child.wait().expect("the shell exits");
    pid
}
