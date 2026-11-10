//! Process follow tests: a follow reads an ended program's files, waits for a
//! running one, stops it on a limit, and never signals an ended record.

use osq_kernel_harnesses::{FollowLimits, ProcessFiles, follow_process};
use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};

/// The longest a stopped program may take to exit after the follow returns.
const EXIT_LIMIT: Duration = Duration::from_secs(1);

/// The pause between two checks that a program exited.
const EXIT_POLL: Duration = Duration::from_millis(10);

/// The grace every limit row gives the follow.
const KILL_GRACE: Duration = Duration::from_millis(300);

/// The poll every call uses.
const POLL: Duration = Duration::from_millis(20);

/// One row of the "Follow reads an ended program's files" table.
struct ReadRow {
    /// The row's stdout text, or `None` for a missing file.
    stdout: Option<&'static str>,
    /// The row's exit text, or `None` for a missing file.
    exit: Option<&'static str>,
    /// The row's stderr text, or `None` for a missing file.
    stderr: Option<&'static str>,
    /// Whether the row writes a record.
    record: bool,
    /// The lines the follow gives.
    lines: &'static [&'static str],
    /// The outcome's exit code.
    exit_code: i32,
    /// The outcome's stderr.
    outcome_stderr: &'static str,
}

/// The rows of the "Follow reads an ended program's files" table, in table order.
const READ_ROWS: &[ReadRow] = &[
    ReadRow {
        stdout: Some("a\n\nb"),
        exit: Some("0\n"),
        stderr: Some("warn\n"),
        record: true,
        lines: &["a", "b"],
        exit_code: 0,
        outcome_stderr: "warn\n",
    },
    ReadRow {
        stdout: Some("a\n"),
        exit: None,
        stderr: None,
        record: true,
        lines: &["a"],
        exit_code: 1,
        outcome_stderr: "",
    },
    ReadRow {
        stdout: Some("a\n"),
        exit: Some("7"),
        stderr: None,
        record: false,
        lines: &["a"],
        exit_code: 1,
        outcome_stderr: "",
    },
    ReadRow {
        stdout: None,
        exit: Some("3\n"),
        stderr: None,
        record: true,
        lines: &[],
        exit_code: 3,
        outcome_stderr: "",
    },
];

/// One row of the "Follow limits" table.
struct LimitRow {
    /// How old the record file's modified time is.
    age: Duration,
    /// The row's timeout, or none.
    timeout: Option<Duration>,
    /// The row's stall, or none.
    stall: Option<Duration>,
    /// Whether the outcome is timed out.
    timed_out: bool,
    /// Whether the outcome is stalled.
    stalled: bool,
    /// The outcome's exit code.
    exit_code: i32,
}

/// The rows of the "Follow limits" table, in table order.
const LIMIT_ROWS: &[LimitRow] = &[
    LimitRow {
        age: Duration::ZERO,
        timeout: Some(Duration::from_millis(300)),
        stall: None,
        timed_out: true,
        stalled: false,
        exit_code: 124,
    },
    LimitRow {
        age: Duration::from_secs(10),
        timeout: Some(Duration::from_secs(9)),
        stall: None,
        timed_out: true,
        stalled: false,
        exit_code: 124,
    },
    LimitRow {
        age: Duration::ZERO,
        timeout: None,
        stall: Some(Duration::from_millis(300)),
        timed_out: false,
        stalled: true,
        exit_code: 1,
    },
    LimitRow {
        age: Duration::ZERO,
        timeout: Some(Duration::from_secs(5)),
        stall: Some(Duration::from_millis(300)),
        timed_out: false,
        stalled: true,
        exit_code: 1,
    },
];

/// The program every limit row starts.
const LIMIT_PROGRAM: &str = "i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done";

/// A counter that keeps each test's temporary folder apart.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// Creates a fresh temporary folder under the crate's target folder.
fn temporary_folder(name: &str) -> PathBuf {
    let number = NEXT_FOLDER.fetch_add(1, Ordering::SeqCst);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("process_follow")
        .join(format!("{name}-{number}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the temporary folder is created");
    folder
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent folder"))
        .expect("the parent folder is created");
    fs::write(path, text).expect("the file is written");
}

/// Reads a live process's start ticks from its stat file.
fn live_start_ticks(pid: u32) -> u64 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("the pid has a stat file");
    let mut fields = stat
        .rsplit_once(')')
        .expect("a stat file has a command field")
        .1
        .split_whitespace();
    fields.next().expect("a stat file has a state field");
    fields.next().expect("a stat file has a parent field");
    fields
        .nth(17)
        .expect("a stat file has a start field")
        .parse()
        .expect("the start field is a number")
}

/// Writes the record of one child that leads its own group.
fn write_child_record(path: &Path, child: &Child) {
    let pid = child.id();
    write(
        path,
        &format!(
            "{{\"pid\":{pid},\"pgid\":{pid},\"startTicks\":{}}}\n",
            live_start_ticks(pid)
        ),
    );
}

/// Writes the record of an ended pid with no start ticks, in a live group.
fn write_ended_record(path: &Path, pid: u32, group: u32) {
    write(
        path,
        &format!("{{\"pid\":{pid},\"pgid\":{group},\"startTicks\":null}}\n"),
    );
}

/// Starts one script as the leader of its own process group.
fn spawn_group(script: &str, folder: &Path, stdout: &Path) -> Child {
    let file = File::create(stdout).expect("the stdout file is created");
    Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .current_dir(folder)
        .stdout(Stdio::from(file))
        .process_group(0)
        .spawn()
        .expect("the row's script starts")
}

/// Waits at most one second for a child to exit and reaps it.
fn wait_exit(child: &mut Child) {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return,
            Ok(None) => {
                assert!(
                    started.elapsed() < EXIT_LIMIT,
                    "pid {} is still alive after {EXIT_LIMIT:?}",
                    child.id()
                );
                sleep(EXIT_POLL);
            }
            Err(error) => panic!("cannot wait for pid {}: {error}", child.id()),
        }
    }
}

/// Kills one process group and waits for its leader.
fn stop_group(child: &mut Child) {
    let _ = Command::new("kill")
        .arg("-KILL")
        .arg("--")
        .arg(format!("-{}", child.id()))
        .status();
    wait_exit(child);
}

/// Sets a file's modified time.
fn set_modified(path: &Path, time: SystemTime) {
    File::options()
        .write(true)
        .open(path)
        .expect("the record file opens")
        .set_modified(time)
        .expect("the record file's modified time is set");
}

/// Covers: rust-harnesses/follow-reads-an-ended-program-s-files
#[test]
fn follow_reads_an_ended_program_s_files() {
    for row in READ_ROWS {
        let folder = temporary_folder("read");
        let files = ProcessFiles::at(&folder.join("task"));
        if let Some(text) = row.stdout {
            write(&files.stdout, text);
        }
        if let Some(text) = row.exit {
            write(&files.exit, text);
        }
        if let Some(text) = row.stderr {
            write(&files.stderr, text);
        }
        let record = folder.join("task.process.json");
        if row.record {
            let mut child = Command::new("/bin/sh")
                .arg("-c")
                .arg("exit 0")
                .spawn()
                .expect("the ended program starts");
            let pid = child.id();
            wait_exit(&mut child);
            write_ended_record(&record, pid, pid);
        }
        let limits = FollowLimits {
            timeout: None,
            stall: None,
            kill_grace: KILL_GRACE,
            poll: POLL,
        };
        let mut lines = Vec::new();
        let started = Instant::now();
        let outcome = follow_process(&files, &record, &limits, &mut |line| {
            lines.push(line.to_owned());
        });
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "the follow took {:?} for stdout {:?}",
            started.elapsed(),
            row.stdout
        );
        assert_eq!(row.lines, lines, "stdout {:?}", row.stdout);
        assert_eq!(row.exit_code, outcome.exit_code, "stdout {:?}", row.stdout);
        assert_eq!(
            row.outcome_stderr, outcome.stderr,
            "stdout {:?}",
            row.stdout
        );
        assert!(!outcome.timed_out, "stdout {:?}", row.stdout);
        assert!(!outcome.stalled, "stdout {:?}", row.stdout);
        assert!(!record.exists(), "the record is removed");
    }
}

/// Covers: rust-harnesses/follow-waits-for-a-running-program
#[test]
fn follow_waits_for_a_running_program() {
    let folder = temporary_folder("waits");
    let files = ProcessFiles::at(&folder.join("task"));
    let script = "sleep 0.5; echo late; printf \"0\\n\" > task.exit";
    let mut child = spawn_group(script, &folder, &files.stdout);
    let record = folder.join("task.process.json");
    write_child_record(&record, &child);
    let limits = FollowLimits {
        timeout: None,
        stall: None,
        kill_grace: KILL_GRACE,
        poll: POLL,
    };
    let mut lines = Vec::new();
    let started = Instant::now();
    let outcome = follow_process(&files, &record, &limits, &mut |line| {
        lines.push(line.to_owned());
    });
    let elapsed = started.elapsed();
    assert_eq!(vec!["late".to_owned()], lines);
    assert_eq!(0, outcome.exit_code);
    assert!(elapsed >= KILL_GRACE, "the follow took only {elapsed:?}");
    assert!(
        elapsed < Duration::from_secs(5),
        "the follow took {elapsed:?}"
    );
    assert!(!record.exists(), "the record is removed");
    wait_exit(&mut child);
}

/// Covers: rust-harnesses/follow-limits
#[test]
fn follow_limits() {
    for row in LIMIT_ROWS {
        let folder = temporary_folder("limits");
        let files = ProcessFiles::at(&folder.join("task"));
        let mut child = spawn_group(LIMIT_PROGRAM, &folder, &files.stdout);
        let record = folder.join("task.process.json");
        write_child_record(&record, &child);
        set_modified(
            &record,
            SystemTime::now()
                .checked_sub(row.age)
                .expect("the row's age is representable"),
        );
        let limits = FollowLimits {
            timeout: row.timeout,
            stall: row.stall,
            kill_grace: KILL_GRACE,
            poll: POLL,
        };
        let started = Instant::now();
        let outcome = follow_process(&files, &record, &limits, &mut |_| {});
        let elapsed = started.elapsed();
        assert!(
            elapsed < Duration::from_secs(3),
            "the follow took {elapsed:?} for age {:?}",
            row.age
        );
        if row.stall.is_some() {
            assert!(
                elapsed >= Duration::from_millis(200),
                "the stall fired after only {elapsed:?}"
            );
        }
        assert_eq!(row.timed_out, outcome.timed_out, "age {:?}", row.age);
        assert_eq!(row.stalled, outcome.stalled, "age {:?}", row.age);
        assert_eq!(row.exit_code, outcome.exit_code, "age {:?}", row.age);
        wait_exit(&mut child);
        assert!(!record.exists(), "the record is removed");
    }
}

/// Covers: rust-harnesses/follow-limits
#[test]
fn follow_does_not_stall_a_program_that_ends_within_the_stall() {
    let folder = temporary_folder("short");
    let files = ProcessFiles::at(&folder.join("task"));
    let script = "sleep 0.1; echo done; printf \"0\\n\" > task.exit";
    let mut child = spawn_group(script, &folder, &files.stdout);
    let record = folder.join("task.process.json");
    write_child_record(&record, &child);
    let limits = FollowLimits {
        timeout: None,
        stall: Some(Duration::from_secs(5)),
        kill_grace: KILL_GRACE,
        poll: POLL,
    };
    let mut lines = Vec::new();
    let outcome = follow_process(&files, &record, &limits, &mut |line| {
        lines.push(line.to_owned());
    });
    assert_eq!(vec!["done".to_owned()], lines);
    assert!(!outcome.stalled);
    assert!(!outcome.timed_out);
    assert_eq!(0, outcome.exit_code);
    assert!(!record.exists(), "the record is removed");
    wait_exit(&mut child);
}

/// Covers: rust-harnesses/follow-limits
#[test]
fn follow_resets_the_stall_clock_for_every_line() {
    let folder = temporary_folder("ticking");
    let files = ProcessFiles::at(&folder.join("task"));
    let script = "i=0; while [ $i -lt 10 ]; do echo tick; sleep 0.1; \
                  i=$((i+1)); done; printf \"0\\n\" > task.exit";
    let mut child = spawn_group(script, &folder, &files.stdout);
    let record = folder.join("task.process.json");
    write_child_record(&record, &child);
    let limits = FollowLimits {
        timeout: None,
        stall: Some(Duration::from_millis(300)),
        kill_grace: KILL_GRACE,
        poll: POLL,
    };
    let mut lines = Vec::new();
    let outcome = follow_process(&files, &record, &limits, &mut |line| {
        lines.push(line.to_owned());
    });
    assert_eq!(vec!["tick".to_owned(); 10], lines);
    assert!(!outcome.stalled);
    assert!(!outcome.timed_out);
    assert_eq!(0, outcome.exit_code);
    assert!(!record.exists(), "the record is removed");
    wait_exit(&mut child);
}

/// Covers: rust-harnesses/an-ended-record-s-group-is-never-signalled
#[test]
fn an_ended_record_s_group_is_never_signalled() {
    let folder = temporary_folder("ended-group");
    let files = ProcessFiles::at(&folder.join("task"));
    let mut ended = Command::new("/bin/sh")
        .arg("-c")
        .arg("exit 0")
        .spawn()
        .expect("the ended program starts");
    let ended_pid = ended.id();
    wait_exit(&mut ended);
    let mut running = spawn_group(LIMIT_PROGRAM, &folder, &files.stdout);
    let record = folder.join("task.process.json");
    write_ended_record(&record, ended_pid, running.id());
    let limits = FollowLimits {
        timeout: Some(Duration::from_millis(100)),
        stall: None,
        kill_grace: KILL_GRACE,
        poll: POLL,
    };
    let started = Instant::now();
    let outcome = follow_process(&files, &record, &limits, &mut |_| {});
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(!outcome.timed_out);
    assert!(
        running
            .try_wait()
            .expect("the running program can be checked")
            .is_none(),
        "the running program was signalled"
    );
    stop_group(&mut running);
}
