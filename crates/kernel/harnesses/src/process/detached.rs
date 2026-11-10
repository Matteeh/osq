//! Running a program detached, with its output and exit code going to files.
//!
//! The shell writes the program's exit code after it ends, and the caller
//! follows the started group from the files, so the program outlives an osq
//! that dies (ADR 032 section 3).

use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::follow::{FollowLimits, ProcessFiles, follow_reading};
use super::record::{ProcessRecord, live_start_ticks, remove_record, write_record};
use super::{ProcessError, ProcessOutcome, ProcessSpec, ProcessWatch};

/// The shell every detached program runs through.
const SHELL: &str = "/bin/sh";

/// The wrapper that runs the program and writes its exit code to `$0`.
const WRAPPER: &str = "\"$@\"; printf \"%s\\n\" \"$?\" > \"$0\"";

/// The message a program that is not a runnable file gives.
const NOT_FOUND: &str = "program not found";

/// The execute bits a program file needs.
const EXECUTE_BITS: u32 = 0o111;

/// Runs one program with its output and exit code going to files.
///
/// The program is found through `spec.env`'s `PATH` unless its name holds a
/// `/`. Its stdout and stderr go to the files, a wrapper shell writes its exit
/// code to the exit file, and the run follows the group from those files. The
/// record is written when `watch.record` is set and removed when the run ends.
///
/// # Errors
///
/// Returns [`ProcessError::Spawn`] with the message `program not found` when
/// the program is not a runnable file, or when the shell cannot be started.
///
/// Implements: rust-harnesses/detached-process
pub fn run_process_detached(
    spec: &ProcessSpec,
    files: &ProcessFiles,
    watch: &ProcessWatch,
    poll: Duration,
    on_line: &mut dyn FnMut(&str),
) -> Result<ProcessOutcome, ProcessError> {
    let program = find_program(spec)?;
    let stdout = create_output(&files.stdout, spec)?;
    let stderr = create_output(&files.stderr, spec)?;
    ensure_parent(&files.exit);
    let _ = fs::remove_file(&files.exit);
    let started = Instant::now();
    let mut child = spawn(spec, files, &program, stdout, stderr)?;
    let pid = child.id();
    let record = ProcessRecord {
        pid,
        pgid: pid,
        start_ticks: live_start_ticks(pid),
    };
    if let Some(path) = &watch.record {
        write_record(path, &record);
    }
    let limits = FollowLimits {
        timeout: spec.timeout,
        stall: watch.stall,
        kill_grace: spec.kill_grace,
        poll,
    };
    let outcome = follow_reading(
        files,
        Some(record),
        watch.record.as_deref(),
        started,
        &limits,
        on_line,
    );
    let _ = child.wait();
    if let Some(path) = &watch.record {
        remove_record(path);
    }
    Ok(outcome)
}

/// Finds the program, as it is when it holds a `/`, or through `PATH`.
fn find_program(spec: &ProcessSpec) -> Result<PathBuf, ProcessError> {
    if spec.program.contains('/') {
        let path = Path::new(&spec.program);
        let joined = if path.is_absolute() {
            path.to_path_buf()
        } else {
            spec.cwd.join(path)
        };
        return runnable(&joined)
            .then_some(joined)
            .ok_or_else(|| not_found(spec));
    }
    let path = spec.env.get("PATH").ok_or_else(|| not_found(spec))?;
    for folder in path.split(':') {
        let candidate = Path::new(folder).join(&spec.program);
        if runnable(&candidate) {
            return Ok(candidate);
        }
    }
    Err(not_found(spec))
}

/// Whether one path is a file with an execute bit.
fn runnable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| {
        metadata.is_file() && metadata.permissions().mode() & EXECUTE_BITS != 0
    })
}

/// The error a program that is not a runnable file gives.
fn not_found(spec: &ProcessSpec) -> ProcessError {
    ProcessError::Spawn {
        program: spec.program.clone(),
        message: NOT_FOUND.to_owned(),
    }
}

/// Creates or empties one output file, creating its folder.
fn create_output(path: &Path, spec: &ProcessSpec) -> Result<File, ProcessError> {
    ensure_parent(path);
    File::create(path).map_err(|error| ProcessError::Spawn {
        program: spec.program.clone(),
        message: error.to_string(),
    })
}

/// Creates one file's parent folder, failing nothing.
fn ensure_parent(path: &Path) {
    if let Some(folder) = path.parent() {
        let _ = fs::create_dir_all(folder);
    }
}

/// Starts the wrapper shell in its new group with the files as its output.
fn spawn(
    spec: &ProcessSpec,
    files: &ProcessFiles,
    program: &Path,
    stdout: File,
    stderr: File,
) -> Result<std::process::Child, ProcessError> {
    Command::new(SHELL)
        .arg("-c")
        .arg(WRAPPER)
        .arg(&files.exit)
        .arg(program)
        .args(&spec.args)
        .current_dir(&spec.cwd)
        .env_clear()
        .envs(&spec.env)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr))
        .process_group(0)
        .spawn()
        .map_err(|error| ProcessError::Spawn {
            program: SHELL.to_owned(),
            message: error.to_string(),
        })
}
