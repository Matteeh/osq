//! Reading a `/proc`-shaped table and naming the processes that outlived their run.
//!
//! Implements: rust-harnesses/process-table
//! Implements: rust-harnesses/stray-processes
//! Implements: rust-harnesses/stray-check-text

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Seconds between clock ticks in `/proc/<pid>/stat` on Linux.
const TICKS_PER_SECOND: f64 = 100.0;

/// The `SIGTERM` bit in a `/proc/<pid>/status` `SigIgn` value.
const SIGTERM_BIT: u32 = 14;

/// The suffix the kernel adds to a deleted working folder's link target.
const DELETED_SUFFIX: &str = " (deleted)";

/// The longest command a stray line shows before cutting it.
const COMMAND_CHARS: usize = 60;

/// Seconds in a minute.
const MINUTE: u64 = 60;

/// Seconds in an hour.
const HOUR: u64 = 60 * MINUTE;

/// Seconds in a day.
const DAY: u64 = 24 * HOUR;

/// The Linux `/proc`-shaped process table read at one moment.
///
/// Implements: rust-harnesses/process-table
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessTable {
    /// Seconds since the machine started, from `/proc/uptime`.
    pub uptime_seconds: f64,
    /// The readable processes, in pid order.
    pub processes: Vec<ProcessEntry>,
}

/// One process from a `/proc`-shaped table.
///
/// Implements: rust-harnesses/process-table
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessEntry {
    /// The process id.
    pub pid: u64,
    /// The parent process id.
    pub ppid: u64,
    /// How many seconds the process has run.
    pub age_seconds: u64,
    /// The folder the process runs in.
    pub cwd: PathBuf,
    /// The process's command line, parts joined by spaces.
    pub command: String,
    /// Whether the process ignores `SIGTERM`.
    pub ignores_term: bool,
}

/// The folder rules and recorded pids that decide whether a process is a stray.
///
/// Implements: rust-harnesses/stray-processes
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrayRules {
    /// The project's worktree root, after the setting's path forms are resolved.
    worktree_root: PathBuf,
    /// The project's `target/tmp` folder.
    target_tmp: PathBuf,
    /// The project's `openspec/changes` folder.
    changes: PathBuf,
    /// The machine's temporary folder.
    temp_dir: PathBuf,
    /// Pids a live osq run already recorded.
    recorded: BTreeSet<u64>,
    /// The age at which an osq process counts as stale.
    stale_seconds: u64,
}

/// One process that osq started and that outlived its run.
///
/// Implements: rust-harnesses/stray-processes
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stray {
    /// The process id to stop.
    pub pid: u64,
    /// How many seconds the process has run.
    pub age_seconds: u64,
    /// The folder the process runs in.
    pub cwd: PathBuf,
    /// The process's command line.
    pub command: String,
    /// Whether stopping the process needs `kill -9`.
    pub ignores_term: bool,
}

/// What one stray check found, or why it could not run.
///
/// Implements: rust-harnesses/stray-check-text
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StrayCheck {
    /// The process table could not be read.
    NotRun {
        /// The folder the check tried to read.
        proc_root: PathBuf,
    },
    /// The strays found in the process table.
    Found(Vec<Stray>),
}

/// Reads a Linux `/proc`-shaped folder into a process table.
///
/// Implements: rust-harnesses/process-table
#[must_use]
pub fn read_processes(proc_root: &Path) -> Option<ProcessTable> {
    let uptime_seconds = read_uptime(proc_root)?;
    let mut processes = read_entries(proc_root, uptime_seconds);
    processes.sort_by_key(|process| process.pid);
    Some(ProcessTable {
        uptime_seconds,
        processes,
    })
}

/// Reads the first number of the folder's `uptime` file, or `None` without it.
fn read_uptime(proc_root: &Path) -> Option<f64> {
    if !proc_root.is_dir() {
        return None;
    }
    let text = fs::read_to_string(proc_root.join("uptime")).ok()?;
    text.split_whitespace().next()?.parse().ok()
}

/// Reads every entry of the folder whose name is an ASCII pid.
fn read_entries(proc_root: &Path, uptime_seconds: f64) -> Vec<ProcessEntry> {
    let Ok(entries) = fs::read_dir(proc_root) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let pid = ascii_pid(&entry.file_name())?;
            read_entry(&entry.path(), pid, uptime_seconds)
        })
        .collect()
}

/// A folder name as a pid, when every byte of it is an ASCII digit.
fn ascii_pid(name: &std::ffi::OsStr) -> Option<u64> {
    let text = name.to_str()?;
    if text.bytes().all(|byte| byte.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}

/// Reads one pid folder, leaving out a process whose fields cannot be used.
fn read_entry(folder: &Path, pid: u64, uptime_seconds: f64) -> Option<ProcessEntry> {
    let stat = fs::read_to_string(folder.join("stat")).ok()?;
    let (parent_pid, start_ticks) = parse_stat(&stat)?;
    let cwd = read_cwd(folder)?;
    let command = read_command(folder);
    if command.is_empty() {
        return None;
    }
    Some(ProcessEntry {
        pid,
        ppid: parent_pid,
        age_seconds: age_seconds(uptime_seconds, start_ticks),
        cwd,
        command,
        ignores_term: read_ignores_term(folder),
    })
}

/// Reads a process's parent and start time from the fields after its last `)`.
pub(crate) fn parse_stat(stat: &str) -> Option<(u64, u64)> {
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace();
    fields.next()?;
    let ppid = fields.next()?.parse().ok()?;
    let start_ticks = fields.nth(17)?.parse().ok()?;
    Some((ppid, start_ticks))
}

/// Reads a process's start time, field 22, from its stat text.
pub(crate) fn stat_start_ticks(stat: &str) -> Option<u64> {
    parse_stat(stat).map(|(_, start_ticks)| start_ticks)
}

/// Reads a process's working folder, without the deleted suffix.
fn read_cwd(folder: &Path) -> Option<PathBuf> {
    let target = fs::read_link(folder.join("cwd")).ok()?;
    let text = target.to_string_lossy();
    Some(PathBuf::from(
        text.strip_suffix(DELETED_SUFFIX).unwrap_or(&text),
    ))
}

/// Reads a process's command line, dropping empty NUL-separated parts.
fn read_command(folder: &Path) -> String {
    let Ok(bytes) = fs::read(folder.join("cmdline")) else {
        return String::new();
    };
    let text = String::from_utf8_lossy(&bytes);
    text.split('\0')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether a process's status says it ignores `SIGTERM`.
fn read_ignores_term(folder: &Path) -> bool {
    let Ok(status) = fs::read_to_string(folder.join("status")) else {
        return false;
    };
    status
        .lines()
        .find_map(|line| line.strip_prefix("SigIgn:"))
        .and_then(|value| u64::from_str_radix(value.trim(), 16).ok())
        .is_some_and(|ignored| ignored & (1 << SIGTERM_BIT) != 0)
}

/// A process's age in whole seconds, never below zero.
fn age_seconds(uptime_seconds: f64, start_ticks: u64) -> u64 {
    let started = start_ticks.to_string().parse::<f64>().unwrap_or(f64::MAX) / TICKS_PER_SECOND;
    whole_seconds(uptime_seconds - started)
}

/// A non-negative float as whole seconds without a lossy cast.
fn whole_seconds(seconds: f64) -> u64 {
    seconds
        .max(0.0)
        .floor()
        .to_string()
        .parse()
        .unwrap_or(u64::MAX)
}

impl StrayRules {
    /// Builds the rules for one project's stray check.
    ///
    /// Implements: rust-harnesses/stray-processes
    #[must_use]
    pub fn for_project(
        project_root: &Path,
        worktree_root: &Path,
        home: &Path,
        temp_dir: &Path,
        recorded: BTreeSet<u64>,
        stale_seconds: u64,
    ) -> Self {
        Self {
            worktree_root: resolve_worktree_root(project_root, worktree_root, home),
            target_tmp: project_root.join("target").join("tmp"),
            changes: project_root.join("openspec").join("changes"),
            temp_dir: temp_dir.to_path_buf(),
            recorded,
            stale_seconds,
        }
    }

    /// Whether a folder belongs to osq's worktrees, changes, target or temp runs.
    fn owns(&self, cwd: &Path) -> bool {
        cwd.starts_with(&self.worktree_root)
            || cwd.starts_with(&self.target_tmp)
            || cwd.starts_with(&self.changes)
            || self.is_osq_temp(cwd)
    }

    /// Whether a folder is below the temporary folder's `osq-*` child.
    fn is_osq_temp(&self, cwd: &Path) -> bool {
        cwd.strip_prefix(&self.temp_dir)
            .ok()
            .and_then(|relative| relative.components().next())
            .and_then(|component| component.as_os_str().to_str())
            .is_some_and(|name| name.starts_with("osq-"))
    }
}

/// Resolves the worktree setting's `~/` and relative forms.
fn resolve_worktree_root(project_root: &Path, setting: &Path, home: &Path) -> PathBuf {
    let path = match setting.strip_prefix("~") {
        Ok(relative) => home.join(relative),
        Err(_) => setting.to_path_buf(),
    };
    if path.is_absolute() {
        path
    } else {
        project_root.join(path)
    }
}

/// Finds every process osq started that outlived its run, in pid order.
///
/// Implements: rust-harnesses/stray-processes
#[must_use]
pub fn find_strays(table: &ProcessTable, rules: &StrayRules) -> Vec<Stray> {
    let parents = table
        .processes
        .iter()
        .map(|process| (process.pid, process.ppid))
        .collect::<BTreeMap<_, _>>();
    let mut strays = table
        .processes
        .iter()
        .filter(|process| rules.owns(&process.cwd))
        .filter(|process| process.age_seconds >= rules.stale_seconds)
        .filter(|process| !is_recorded(process.pid, &parents, &rules.recorded))
        .map(Stray::from)
        .collect::<Vec<_>>();
    strays.sort_by_key(|stray| stray.pid);
    strays
}

/// Whether a process or one of its ancestors is a pid osq recorded.
fn is_recorded(pid: u64, parents: &BTreeMap<u64, u64>, recorded: &BTreeSet<u64>) -> bool {
    let mut current = pid;
    let mut seen = BTreeSet::new();
    loop {
        if current <= 1 {
            return false;
        }
        if !seen.insert(current) {
            return false;
        }
        if recorded.contains(&current) {
            return true;
        }
        let Some(parent) = parents.get(&current) else {
            return false;
        };
        current = *parent;
    }
}

impl From<&ProcessEntry> for Stray {
    /// Keeps the fields a stray line needs from one process.
    fn from(process: &ProcessEntry) -> Self {
        Self {
            pid: process.pid,
            age_seconds: process.age_seconds,
            cwd: process.cwd.clone(),
            command: process.command.clone(),
            ignores_term: process.ignores_term,
        }
    }
}

/// Reads a process table and finds its strays, or says the table is missing.
///
/// Implements: rust-harnesses/stray-check-text
#[must_use]
pub fn stray_check(proc_root: &Path, rules: &StrayRules) -> StrayCheck {
    read_processes(proc_root).map_or_else(
        || StrayCheck::NotRun {
            proc_root: proc_root.to_path_buf(),
        },
        |table| StrayCheck::Found(find_strays(&table, rules)),
    )
}

impl StrayCheck {
    /// The doctor's warning line, or `None` when there is nothing to warn about.
    ///
    /// Implements: rust-harnesses/stray-check-text
    #[must_use]
    pub fn doctor_line(&self) -> Option<String> {
        match self {
            Self::NotRun { proc_root } => Some(format!(
                "[warn] stray-processes: not run: {} is missing",
                proc_root.display()
            )),
            Self::Found(strays) if strays.is_empty() => None,
            Self::Found(strays) => Some(found_line(strays)),
        }
    }

    /// How many strays the check found, or zero when it did not run.
    ///
    /// Implements: rust-harnesses/stray-check-text
    #[must_use]
    pub fn count(&self) -> usize {
        match self {
            Self::NotRun { .. } => 0,
            Self::Found(strays) => strays.len(),
        }
    }
}

/// The warning line for one non-empty list of strays.
fn found_line(strays: &[Stray]) -> String {
    let noun = if strays.len() == 1 {
        "process"
    } else {
        "processes"
    };
    let entries = strays
        .iter()
        .map(stray_entry)
        .collect::<Vec<_>>()
        .join("; ");
    format!(
        "[warn] stray-processes: {} stray {noun}: {entries}",
        strays.len()
    )
}

/// One stray's entry in the warning line.
fn stray_entry(stray: &Stray) -> String {
    let signal = if stray.ignores_term {
        "kill -9"
    } else {
        "kill"
    };
    format!(
        "pid {}, {}, {}, {} ({signal} {})",
        stray.pid,
        age_text(stray.age_seconds),
        stray.cwd.display(),
        command_text(&stray.command),
        stray.pid
    )
}

/// A stray's age as days and hours, hours and minutes, or minutes.
fn age_text(seconds: u64) -> String {
    if seconds >= DAY {
        format!("{}d {}h", seconds / DAY, seconds % DAY / HOUR)
    } else if seconds >= HOUR {
        format!("{}h {}m", seconds / HOUR, seconds % HOUR / MINUTE)
    } else {
        format!("{}m", seconds / MINUTE)
    }
}

/// A command, cut by characters to the line's limit.
fn command_text(command: &str) -> String {
    if command.chars().count() > COMMAND_CHARS {
        let cut = command.chars().take(COMMAND_CHARS).collect::<String>();
        format!("{cut}…")
    } else {
        command.to_owned()
    }
}
