//! Reading a pass's inputs: the changes across trees, the holds and the
//! conflicts a trial merge finds.
//!
//! Implements: rust-loop/pass-changes
//! Implements: rust-loop/next-task
//! Implements: rust-loop/pass-holds
//! Implements: rust-loop/pass-conflicts

use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use osq_core::event::{ConflictFoundData, Envelope, Event, event_line};
use osq_core::{ChangeStatus, parse_event_line};
use osq_kernel_config::{Config, ConfigError};
use osq_kernel_storage::{
    AutopilotStop, ChangeEntry, ChangeSnapshot, Location, TreeCandidate, change_trees,
    list_changes, list_tree_changes, read_autopilot_stop, read_usage_pause, timestamp_ms,
};
use osq_kernel_sync::TrialMerge;
use osq_kernel_vcs::{GitVcs, Vcs, VcsError, Worktree, project_git_root};

use crate::active::{ActiveState, LoopError, schedule_entries};

/// The default branch when the config names none.
const DEFAULT_BRANCH: &str = "main";

/// One active change a pass works on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassChange {
    /// The change's id.
    pub id: String,
    /// The change folder's name.
    pub folder: String,
    /// The change folder's path in the tree that holds it.
    pub path: PathBuf,
    /// The change's state.
    pub state: ActiveState,
    /// The first task not done, or none when the change waits.
    pub next_task: Option<String>,
}

/// Every active change a pass works on and the changes to start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassChanges {
    /// One entry per active change, in listing order.
    pub changes: Vec<PassChange>,
    /// The ids of the changes core starts.
    pub start: Vec<String>,
}

/// Why reading a pass's inputs failed.
#[derive(Debug)]
pub enum PassError {
    /// A git read failed.
    Vcs(VcsError),
    /// A change folder did not read.
    Read(LoopError),
    /// `osq.toml` was refused.
    Config(ConfigError),
    /// A file the pass could not write.
    Io {
        /// The file the pass tried to write.
        file: PathBuf,
        /// The operating system's message.
        message: String,
    },
}

impl fmt::Display for PassError {
    /// Writes the error or message it holds.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vcs(error) => write!(formatter, "{error}"),
            Self::Read(error) => write!(formatter, "{error}"),
            Self::Config(error) => write!(formatter, "{error}"),
            Self::Io { message, .. } => formatter.write_str(message),
        }
    }
}

impl std::error::Error for PassError {
    /// The error that caused this one.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Vcs(error) => Some(error),
            Self::Read(error) => Some(error),
            Self::Config(error) => Some(error),
            Self::Io { .. } => None,
        }
    }
}

/// A usage pause that holds starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldPause {
    /// The change folder the record belongs to.
    pub folder: String,
    /// The paused task.
    pub task: String,
    /// The fixed-form time the task may run again.
    pub until: String,
}

/// Every condition that holds starts.
///
/// The autopilot stop holds only autopilot's own start, rust-loop "Autopilot
/// starts", and its approval, rust-approve "Autopilot approval", as ADR 033
/// decision 9 says, so it never holds a task, land or cut start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holds {
    /// The first live usage pause, in listing order.
    pub pause: Option<HeldPause>,
    /// The autopilot stop record, which holds only autopilot's start and approval.
    pub autopilot_stop: Option<AutopilotStop>,
}

impl Holds {
    /// Whether the pause holds starts.
    ///
    /// Implements: rust-loop/pass-holds
    #[must_use]
    pub fn starts_held(&self) -> bool {
        self.pause.is_some()
    }
}

/// One trial merge that found conflicts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    /// The later change's folder.
    pub folder: String,
    /// The branch it conflicts with.
    pub against: String,
    /// The conflicted paths.
    pub paths: Vec<String>,
}

/// Reads the changes a pass works on from every tree that holds them.
///
/// # Errors
///
/// Returns [`PassError::Vcs`] when the worktree listing fails, and
/// [`PassError::Read`] when a change folder does not read.
///
/// Implements: rust-loop/pass-changes
pub fn pass_changes(root: &Path, config: &Config) -> Result<PassChanges, PassError> {
    let entries = listed_entries(root, config).map_err(PassError::Vcs)?;
    let active: Vec<&ChangeEntry> = entries
        .iter()
        .filter(|entry| entry.location == Location::Active)
        .collect();
    let scheduled = schedule_entries(root, &entries).map_err(PassError::Read)?;
    let mut changes = Vec::with_capacity(scheduled.schedule.changes.len());
    for ((change, snapshot), entry) in scheduled
        .schedule
        .changes
        .into_iter()
        .zip(scheduled.snapshots)
        .zip(active)
    {
        changes.push(PassChange {
            id: change.id,
            folder: change.folder,
            path: entry.path.clone(),
            state: change.state,
            next_task: next_task(&snapshot),
        });
    }
    Ok(PassChanges {
        changes,
        start: scheduled.schedule.start,
    })
}

/// A change's first task not done, or none when the change waits.
fn next_task(snapshot: &ChangeSnapshot) -> Option<String> {
    if waits(snapshot) {
        return None;
    }
    snapshot
        .tasks
        .iter()
        .filter(|task| !task.done)
        .min_by(|left, right| left.id.cmp(&right.id))
        .map(|task| task.id.as_str().to_owned())
}

/// Whether a change waits for a human, a retry or the supervisor.
fn waits(snapshot: &ChangeSnapshot) -> bool {
    !snapshot.approved
        || matches!(
            snapshot.status,
            ChangeStatus::Regressed | ChangeStatus::Dead
        )
        || snapshot.change_regressed.is_some()
        || snapshot.tasks.iter().any(|task| {
            task.markers.dead.is_some()
                || task.markers.regressed.is_some()
                || task.markers.lock.is_some()
        })
}

/// Lists every change of the root's own tree or its worktrees.
///
/// # Errors
///
/// Returns the git error of the worktree listing.
pub(crate) fn listed_entries(root: &Path, config: &Config) -> Result<Vec<ChangeEntry>, VcsError> {
    if git_enabled_root(root, config) {
        return tree_entries(root, config);
    }
    Ok(list_changes(root))
}

/// Whether git is on and `root` is a repository's top level.
pub(crate) fn git_enabled_root(root: &Path, config: &Config) -> bool {
    matches!(project_git_root(root, config), Ok(Some(_)))
}

/// Lists the changes of the root and its git worktrees.
fn tree_entries(root: &Path, config: &Config) -> Result<Vec<ChangeEntry>, VcsError> {
    let worktrees = GitVcs::new(root)
        .with_timeouts(&config.timeouts)
        .worktree_list()?;
    let candidates: Vec<TreeCandidate> = worktrees.iter().map(candidate).collect();
    Ok(list_tree_changes(&change_trees(root, &candidates, &[])))
}

/// Turns one git worktree into a tree candidate.
fn candidate(worktree: &Worktree) -> TreeCandidate {
    TreeCandidate {
        path: PathBuf::from(&worktree.path),
        branch: worktree.branch.clone(),
    }
}

/// Reads the conditions that hold starts into one value.
///
/// The autopilot stop holds only autopilot's own start, rust-loop "Autopilot
/// starts", and its approval, rust-approve "Autopilot approval", as ADR 033
/// decision 9 says, so it never holds a task, land or cut start.
///
/// Implements: rust-loop/pass-holds
#[must_use]
pub fn read_holds(root: &Path, changes: &[PassChange], now_ms: i64) -> Holds {
    let pause = changes.iter().find_map(|change| {
        let record = read_usage_pause(&change.path)?;
        let until = timestamp_ms(&record.until)?;
        (until > now_ms).then(|| HeldPause {
            folder: change.folder.clone(),
            task: record.task,
            until: record.until,
        })
    });
    Holds {
        pause,
        autopilot_stop: read_autopilot_stop(root),
    }
}

/// Trial-merges each running change and records the conflicts found.
///
/// # Errors
///
/// Returns [`PassError::Vcs`] when a git read or trial merge fails, and
/// [`PassError::Io`] when a conflict line cannot be read or appended.
///
/// Implements: rust-loop/pass-conflicts
pub fn find_conflicts(
    root: &Path,
    config: &Config,
    changes: &[PassChange],
    now_ms: i64,
) -> Result<Vec<Conflict>, PassError> {
    if !git_enabled_root(root, config) {
        return Ok(Vec::new());
    }
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let merge = TrialMerge::new(root, &config.timeouts);
    let default_branch = default_branch(&vcs, config)?;
    let running = running_branches(&vcs, changes)?;
    let mut conflicts = Vec::new();
    for (index, (change, branch, commit)) in running.iter().enumerate() {
        if commit.is_none() {
            continue;
        }
        let mut theirs = vec![default_branch.clone()];
        for (_, earlier, earlier_commit) in &running[..index] {
            if earlier_commit.is_some() {
                theirs.push(earlier.clone());
            }
        }
        for against in theirs {
            let paths = merge
                .conflicts(branch, &against, &change.folder)
                .map_err(PassError::Vcs)?;
            if !paths.is_empty() {
                conflicts.push(Conflict {
                    folder: change.folder.clone(),
                    against,
                    paths,
                });
            }
        }
    }
    record_conflicts(changes, &conflicts, now_ms)?;
    Ok(conflicts)
}

/// The default branch, as rust-run's sync names it.
fn default_branch(vcs: &GitVcs, config: &Config) -> Result<String, PassError> {
    let fallback = config
        .vcs
        .default_branch
        .as_deref()
        .unwrap_or(DEFAULT_BRANCH);
    vcs.default_branch(fallback).map_err(PassError::Vcs)
}

/// One running change with its branch and the commit that branch names.
type RunningBranch<'a> = (&'a PassChange, String, Option<String>);

/// Every running change with its branch and the commit that branch names.
fn running_branches<'a>(
    vcs: &GitVcs,
    changes: &'a [PassChange],
) -> Result<Vec<RunningBranch<'a>>, PassError> {
    changes
        .iter()
        .filter(|change| change.state == ActiveState::Running)
        .map(|change| {
            let branch = format!("osq/{}", change.folder);
            let commit = vcs.commit_of(&branch).map_err(PassError::Vcs)?;
            Ok((change, branch, commit))
        })
        .collect()
}

/// Appends one conflict line per conflict that is not already recorded.
fn record_conflicts(
    changes: &[PassChange],
    conflicts: &[Conflict],
    now_ms: i64,
) -> Result<(), PassError> {
    for conflict in conflicts {
        let Some(change) = changes
            .iter()
            .find(|change| change.folder == conflict.folder)
        else {
            continue;
        };
        let file = change.path.join(".run").join("events").join("change.jsonl");
        if last_conflict(&file)?
            .is_some_and(|last| last.0 == conflict.against && last.1 == conflict.paths)
        {
            continue;
        }
        let envelope = Envelope {
            timestamp: format_utc(now_ms),
            event: Event::ConflictFound(ConflictFoundData {
                against: conflict.against.clone(),
                paths: conflict.paths.clone(),
            }),
        };
        append_event_line(&file, &event_line(&envelope))?;
    }
    Ok(())
}

/// The last `conflict_found` line of an events file, or none without one.
fn last_conflict(file: &Path) -> Result<Option<(String, Vec<String>)>, PassError> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_error(file, &error)),
    };
    Ok(text
        .lines()
        .filter_map(|line| match parse_event_line(line) {
            Ok(Envelope {
                event: Event::ConflictFound(data),
                ..
            }) => Some((data.against, data.paths)),
            _ => None,
        })
        .next_back())
}

/// Appends one line to a file through storage, creating its folder.
fn append_event_line(file: &Path, line: &str) -> Result<(), PassError> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|error| io_error(file, &error))?;
    }
    osq_kernel_storage::append_line(file, line).map_err(|error| io_error(file, &error))
}

/// Builds an I/O error for a file.
fn io_error(file: &Path, error: &std::io::Error) -> PassError {
    PassError::Io {
        file: file.to_path_buf(),
        message: error.to_string(),
    }
}

/// Writes epoch milliseconds as `YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC.
fn format_utc(ms: i64) -> String {
    let seconds = ms.div_euclid(1000);
    let millis = ms.rem_euclid(1000);
    let days = seconds.div_euclid(86_400);
    let day_seconds = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = day_seconds / 3_600;
    let minute = (day_seconds % 3_600) / 60;
    let second = day_seconds % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

/// Turns days since the Unix epoch into a proleptic Gregorian date.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = if month <= 2 { year + 1 } else { year };
    (year, month, day)
}
