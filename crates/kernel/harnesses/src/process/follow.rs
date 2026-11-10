//! Following a detached program from its output files and process record.
//!
//! The follow reads only files, so a program a dead osq started keeps running
//! and a later osq can finish it (ADR 032 section 3).

use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};

mod reader;

use reader::StdoutReader;

use super::ProcessOutcome;
use super::record::{ProcessRecord, process_ended, read_process_record, remove_record};
use super::runner::signal_group;
use super::stop::stop_process_group;

/// The folder the kernel reads its process table from.
const PROC_ROOT: &str = "/proc";

/// The suffix of a program's stdout file.
const STDOUT_SUFFIX: &str = ".jsonl";

/// The suffix of a program's stderr file.
const STDERR_SUFFIX: &str = ".stderr";

/// The suffix of a program's exit file.
const EXIT_SUFFIX: &str = ".exit";

/// The files one detached program writes its output and exit code to.
///
/// Implements: rust-harnesses/process-follow
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessFiles {
    /// The file holding the program's stdout lines.
    pub stdout: PathBuf,
    /// The file holding everything the program wrote to stderr.
    pub stderr: PathBuf,
    /// The file holding the program's exit code.
    pub exit: PathBuf,
}

impl ProcessFiles {
    /// Gives the three files that share one stem, each with its own suffix.
    ///
    /// Implements: rust-harnesses/process-follow
    #[must_use]
    pub fn at(stem: &Path) -> Self {
        Self {
            stdout: with_suffix(stem, STDOUT_SUFFIX),
            stderr: with_suffix(stem, STDERR_SUFFIX),
            exit: with_suffix(stem, EXIT_SUFFIX),
        }
    }
}

/// The deadline and stop settings one follow uses.
///
/// Implements: rust-harnesses/process-follow
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FollowLimits {
    /// How long the program may run, or `None` for no limit.
    pub timeout: Option<Duration>,
    /// How long the program may write no stdout line.
    pub stall: Option<Duration>,
    /// How long a stopped group has before it is killed.
    pub kill_grace: Duration,
    /// How often the follow reads the output files.
    pub poll: Duration,
}

/// Follows a program another caller started, reading only files.
///
/// The record is read once. The program has ended when the record does not
/// read, when its process is gone, or when it is a zombie. Until then every
/// `limits.poll` the follow gives each new stdout line to `on_line`, stops the
/// group when the timeout or the stall passes, and kills the group when a
/// program it saw running ends.
///
/// Implements: rust-harnesses/process-follow
#[must_use]
pub fn follow_process(
    files: &ProcessFiles,
    record: &Path,
    limits: &FollowLimits,
    on_line: &mut dyn FnMut(&str),
) -> ProcessOutcome {
    let process = read_process_record(record);
    let start = start_from_record(record);
    follow_reading(files, process, Some(record), start, limits, on_line)
}

/// Follows one program whose record the caller already has.
///
/// The public follow reads its record from a file; a detached run hands the
/// record of the shell it just started here, so both use the same loop.
pub(super) fn follow_reading(
    files: &ProcessFiles,
    process: Option<ProcessRecord>,
    record_path: Option<&Path>,
    start: Instant,
    limits: &FollowLimits,
    on_line: &mut dyn FnMut(&str),
) -> ProcessOutcome {
    let mut reader = StdoutReader::new(&files.stdout);
    let active = process
        .as_ref()
        .is_some_and(|record| !process_ended(Path::new(PROC_ROOT), record));
    let timeout_at = limits.timeout.map(|limit| start + limit);
    let mut stall_at = limits
        .stall
        .map(|limit| start.max(stdout_modified(&files.stdout, start)) + limit);
    let (mut timed_out, mut stalled) = (false, false);
    loop {
        reader.read_new(on_line, &mut stall_at, limits.stall, Instant::now());
        let Some(record) = process.as_ref().filter(|_| active) else {
            break;
        };
        if process_ended(Path::new(PROC_ROOT), record) {
            signal_group(record.pgid, "KILL");
            break;
        }
        let now = Instant::now();
        if timeout_at.is_some_and(|deadline| now >= deadline) {
            timed_out = true;
            let _ = stop_process_group(Path::new(PROC_ROOT), record, limits.kill_grace);
            signal_group(record.pgid, "KILL");
            break;
        }
        if stall_at.is_some_and(|deadline| now >= deadline) {
            stalled = true;
            let _ = stop_process_group(Path::new(PROC_ROOT), record, limits.kill_grace);
            signal_group(record.pgid, "KILL");
            break;
        }
        sleep(limits.poll);
    }
    reader.read_new(on_line, &mut stall_at, limits.stall, Instant::now());
    reader.finish(on_line, &mut stall_at, limits.stall, Instant::now());
    if let Some(path) = record_path {
        remove_record(path);
    }
    ProcessOutcome {
        exit_code: exit_code(files, timed_out),
        timed_out,
        stalled,
        stderr: read_stderr(files),
    }
}

/// Builds one path by appending a suffix to the stem's text.
fn with_suffix(stem: &Path, suffix: &str) -> PathBuf {
    let mut text = stem.as_os_str().to_os_string();
    text.push(suffix);
    PathBuf::from(text)
}

/// The instant a record file's modified time names, or the call when missing.
fn start_from_record(record: &Path) -> Instant {
    let now = Instant::now();
    fs::metadata(record)
        .and_then(|metadata| metadata.modified())
        .map_or(now, |modified| instant_of(modified, now))
}

/// The instant a file's modified time names, or `fallback` when missing.
fn stdout_modified(path: &Path, fallback: Instant) -> Instant {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .map_or(fallback, |modified| instant_of(modified, Instant::now()))
}

/// Turns a system time into an instant relative to now, saturating at now.
fn instant_of(time: SystemTime, now: Instant) -> Instant {
    let system_now = SystemTime::now();
    if let Ok(elapsed) = system_now.duration_since(time) {
        now.checked_sub(elapsed).unwrap_or(now)
    } else if let Ok(ahead) = time.duration_since(system_now) {
        now.checked_add(ahead).unwrap_or(now)
    } else {
        now
    }
}

/// Reads the exit code from the exit file, mapping a missing one as the runner does.
fn exit_code(files: &ProcessFiles, timed_out: bool) -> i32 {
    let fallback = if timed_out { 124 } else { 1 };
    let Ok(text) = fs::read_to_string(&files.exit) else {
        return fallback;
    };
    if !text.ends_with('\n') {
        return fallback;
    }
    text.split('\n')
        .next()
        .and_then(|line| line.trim().parse().ok())
        .unwrap_or(fallback)
}

/// Reads the stderr file's text, empty when the file is missing.
fn read_stderr(files: &ProcessFiles) -> String {
    fs::read(&files.stderr).map_or_else(
        |_| String::new(),
        |bytes| String::from_utf8_lossy(&bytes).into_owned(),
    )
}
