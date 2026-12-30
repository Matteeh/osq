//! The loop: one pass of housekeeping, holds, schedule and delivery, and the
//! lanes it starts.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use osq_core::{LandCandidate, StackCut, land_next};
use osq_kernel_config::{Config, autopilot_blocker, load_config};
use osq_kernel_storage::timestamp_ms;
use osq_kernel_vcs::{GitVcs, project_git_root, read_stack_cut, stacked_root};

use super::autopilot::{self, AutopilotJob};
use super::cut::{self, CutJob};
use super::housekeeping::{AdoptableLock, earlier_deadline, reap_changes, record_lane_failures};
use super::land::{self, LandJob};
use super::lane::{self, LaneJob};
use super::report::{LaneMode, LaneOutcome, LaneReport, LoopSetup, PassReport, PassStep, Registry};
use super::worktrees::reported;
use crate::active::ActiveState;
use crate::change_lock::{HolderKind, LockHolder, LockOutcome, WhenBusy, take_change_lock};
use crate::delivery::{DeliveryReport, deliver};
use crate::land::{ArchivedChange, land_candidates};
use crate::pass_input::{Holds, PassChanges, PassError, find_conflicts, pass_changes, read_holds};
use crate::worktrees::rebuild_worktrees;

/// The loop's live lanes, its report channel and its setup.
///
/// Implements: rust-loop/loop-pass
pub struct Loop {
    /// The project root lanes and delivery work in.
    root: PathBuf,
    /// The function each lane and delivery calls for features.
    registry: Registry,
    /// How many commands each lane runs.
    lane_mode: LaneMode,
    /// The loop's report channel's sender, cloned into each lane.
    sender: Sender<LaneReport>,
    /// The loop's report channel's receiver.
    receiver: Receiver<LaneReport>,
    /// The live lanes, keyed by change folder.
    lanes: BTreeMap<String, JoinHandle<()>>,
    /// Reports received and kept for the next pass's housekeeping.
    reports: Vec<LaneReport>,
    /// The commits each land was already tried on, keyed by change folder.
    tried_lands: BTreeMap<String, TriedLand>,
    /// The folder of the live land lane, if one is live.
    landing: Option<String>,
    /// The last worktree display this loop reported, keyed by change folder.
    reported_worktrees: BTreeMap<String, String>,
    /// The earliest time each change may adopt a lock again after its last
    /// lane reported an error, keyed by change folder.
    adoption_wait: BTreeMap<String, i64>,
}

/// The two commits a land was tried on.
struct TriedLand {
    /// The default branch's commit when the land was tried.
    default_tip: Option<String>,
    /// The change's branch commit when the land was tried.
    branch_tip: Option<String>,
}

impl Loop {
    /// Builds a loop from its root, registry and lane mode.
    ///
    /// Implements: rust-loop/loop-pass
    #[must_use]
    pub fn new(setup: LoopSetup) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            root: setup.root,
            registry: setup.registry,
            lane_mode: setup.lane_mode,
            sender,
            receiver,
            lanes: BTreeMap::new(),
            reports: Vec::new(),
            tried_lands: BTreeMap::new(),
            landing: None,
            reported_worktrees: BTreeMap::new(),
            adoption_wait: BTreeMap::new(),
        }
    }

    /// Runs one pass: housekeeping, holds, schedule and delivery.
    ///
    /// # Errors
    ///
    /// Returns [`PassError`] when the config is refused, a change does not
    /// read, a conflict cannot be recorded, or a lane cannot start.
    ///
    /// Implements: rust-loop/loop-pass
    /// Implements: rust-loop/lock-reaping
    /// Implements: rust-loop/land-starts
    pub fn pass(&mut self, now_ms: i64) -> Result<PassReport, PassError> {
        let mut steps = Vec::new();
        steps.push(PassStep::Housekeeping);
        let taken = self.take_lanes();
        let config = load_config(&self.root).map_err(PassError::Config)?;
        self.note_adoption_waits(&taken, now_ms, config.watch.poll);
        let home = std::env::var_os("HOME").map_or_else(PathBuf::new, PathBuf::from);
        let rebuilds = rebuild_worktrees(&self.root, &config, &home)?;
        let worktrees = reported(&mut self.reported_worktrees, rebuilds);
        let changes = pass_changes(&self.root, &config)?;
        record_lane_failures(&changes.changes, &taken, now_ms)?;
        let lanes = taken
            .into_iter()
            .filter(|lane| {
                lane.folder != autopilot::FOLDER || matches!(&lane.outcome, LaneOutcome::Failed(_))
            })
            .collect();
        let reap = reap_changes(
            &changes.changes,
            |change| self.lanes.contains_key(&change.folder),
            &config.timeouts,
            now_ms,
        )?;
        let conflicts = find_conflicts(&self.root, &config, &changes.changes, now_ms)?;

        steps.push(PassStep::Holds);
        let holds = read_holds(&self.root, &changes.changes, now_ms);

        steps.push(PassStep::Schedule);
        let (mut started, busy) = if holds.starts_held() {
            (Vec::new(), Vec::new())
        } else {
            self.schedule(&changes, &reap.adoptable, now_ms)?
        };
        self.start_land(&config, &mut started)?;
        self.start_cuts(&config, &mut started)?;
        self.start_autopilot(&config, &holds)?;

        steps.push(PassStep::Deliver);
        let delivery = self.deliver();
        let pause_deadline = holds
            .pause
            .as_ref()
            .and_then(|pause| timestamp_ms(&pause.until));
        let deadline_ms = earlier_deadline(pause_deadline, reap.deadline_ms);
        let runs = changes
            .changes
            .iter()
            .filter(|change| {
                change.state == ActiveState::Running || started.contains(&change.folder)
            })
            .map(|change| change.path.join(".run"))
            .collect();
        Ok(PassReport {
            steps,
            holds,
            conflicts,
            started,
            busy,
            lanes,
            reaped: reap.reaped,
            stopped: reap.stopped,
            worktrees,
            failures: delivery.failures,
            warnings: delivery.warnings,
            poll: config.watch.poll,
            deadline_ms,
            runs,
        })
    }

    /// Waits until every live lane has reported, keeping its reports.
    ///
    /// Implements: rust-loop/loop-pass
    pub fn wait_lanes(&mut self, timeout: Duration) -> bool {
        let start = Instant::now();
        loop {
            self.drain_reports();
            if self.all_reported() {
                return true;
            }
            let Some(remaining) = timeout.checked_sub(start.elapsed()) else {
                return false;
            };
            if remaining.is_zero() {
                return self.all_reported();
            }
            match self.receiver.recv_timeout(remaining) {
                Ok(report) => self.reports.push(report),
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                    self.drain_reports();
                    return self.all_reported();
                }
            }
        }
    }

    /// Sets or clears when each change may next adopt a lock, from the lane
    /// reports this pass took.
    fn note_adoption_waits(&mut self, reports: &[LaneReport], now_ms: i64, poll: Duration) {
        let poll_ms = i64::try_from(poll.as_millis()).unwrap_or(i64::MAX);
        for report in reports {
            if report.errors.is_empty() {
                self.adoption_wait.remove(&report.folder);
            } else {
                self.adoption_wait
                    .insert(report.folder.clone(), now_ms.saturating_add(poll_ms));
            }
        }
    }

    /// Starts a lane for each change the schedule may run, giving a lane
    /// started for an adoptable task that task as its first.
    fn schedule(
        &mut self,
        changes: &PassChanges,
        adoptable: &[AdoptableLock],
        now_ms: i64,
    ) -> Result<(Vec<String>, Vec<String>), PassError> {
        let mut started = Vec::new();
        let mut busy = Vec::new();
        for change in &changes.changes {
            let selected =
                changes.start.contains(&change.id) || change.state == ActiveState::Running;
            if !selected || self.lanes.contains_key(&change.folder) {
                continue;
            }
            let Some(next_task) = next_scheduled_task(change) else {
                continue;
            };
            let running = change
                .path
                .join(".run")
                .join("running")
                .join(format!("{next_task}.pid"));
            let waiting = running.exists();
            let adopted = waiting && is_adoptable(adoptable, &change.folder, &next_task);
            if waiting && !adopted {
                busy.push(change.folder.clone());
                continue;
            }
            if adopted
                && self
                    .adoption_wait
                    .get(&change.folder)
                    .is_some_and(|earliest| now_ms < *earliest)
            {
                busy.push(change.folder.clone());
                continue;
            }
            let holder = LockHolder::now(HolderKind::Command);
            match take_change_lock(&change.path, &change.folder, &holder, WhenBusy::Skip) {
                Ok(LockOutcome::Held(lock)) => {
                    drop(lock);
                    self.start_lane(change, adopted.then_some(next_task))?;
                    started.push(change.folder.clone());
                }
                Ok(LockOutcome::Skipped) => busy.push(change.folder.clone()),
                Err(error) => {
                    return Err(PassError::Io {
                        file: change.path.join(".run").join("delivery.lock"),
                        message: error.to_string(),
                    });
                }
            }
        }
        Ok((started, busy))
    }

    /// Starts one lane thread for a change, with the first task it was given.
    fn start_lane(
        &mut self,
        change: &crate::pass_input::PassChange,
        first_task: Option<String>,
    ) -> Result<(), PassError> {
        let handle = lane::spawn(LaneJob {
            root: self.root.clone(),
            registry: self.registry,
            id: change.id.clone(),
            folder: change.folder.clone(),
            mode: self.lane_mode,
            first_task,
            sender: self.sender.clone(),
        })
        .map_err(|error| PassError::Io {
            file: change.path.clone(),
            message: error.to_string(),
        })?;
        self.lanes.insert(change.folder.clone(), handle);
        Ok(())
    }

    /// Starts one land lane for the next candidate, if any.
    ///
    /// Implements: rust-loop/land-starts
    fn start_land(&mut self, config: &Config, started: &mut Vec<String>) -> Result<(), PassError> {
        if self.landing.is_some() {
            return Ok(());
        }
        let mut candidates = land_candidates(&self.root, config)?;
        for change in &mut candidates {
            change.candidate.tried = self.was_tried(change);
        }
        let schedule: Vec<LandCandidate> = candidates
            .iter()
            .map(|change| change.candidate.clone())
            .collect();
        let Some(id) = land_next(&schedule, false) else {
            return Ok(());
        };
        let Some(change) = candidates
            .iter()
            .find(|change| chosen(&change.candidate, id))
            .cloned()
        else {
            return Ok(());
        };
        self.tried_lands.insert(
            change.folder.clone(),
            TriedLand {
                default_tip: change.default_tip.clone(),
                branch_tip: change.branch_tip.clone(),
            },
        );
        self.start_land_lane(&change)?;
        started.push(change.folder.clone());
        Ok(())
    }

    /// Whether the candidate was already tried on its two commits.
    ///
    /// Implements: rust-loop/land-starts
    fn was_tried(&self, change: &ArchivedChange) -> bool {
        self.tried_lands.get(&change.folder).is_some_and(|tried| {
            tried.default_tip == change.default_tip && tried.branch_tip == change.branch_tip
        })
    }

    /// Starts the land lane for one candidate.
    ///
    /// Implements: rust-loop/land-starts
    fn start_land_lane(&mut self, change: &ArchivedChange) -> Result<(), PassError> {
        let handle = land::spawn(LandJob {
            root: self.root.clone(),
            registry: self.registry,
            id: change.candidate.id.clone(),
            folder: change.folder.clone(),
            sender: self.sender.clone(),
        })
        .map_err(|error| PassError::Io {
            file: self.root.clone(),
            message: error.to_string(),
        })?;
        self.lanes.insert(change.folder.clone(), handle);
        self.landing = Some(change.folder.clone());
        Ok(())
    }

    /// Starts one cut lane for each stacked approval that may cut or must halt.
    ///
    /// It visits the folders directly under the stacked root in name order,
    /// skipping a halted copy and one whose cut lane is live, and reads each
    /// other copy's decision through rust-vcs `read_stack_cut`. A git error
    /// passes over that folder for this pass.
    ///
    /// Implements: rust-loop/cut-starts
    fn start_cuts(&mut self, config: &Config, started: &mut Vec<String>) -> Result<(), PassError> {
        if !config.vcs.enabled {
            return Ok(());
        }
        let Ok(Some(repo)) = project_git_root(&self.root, config) else {
            return Ok(());
        };
        let home = std::env::var_os("HOME").map_or_else(PathBuf::new, PathBuf::from);
        let stacked = stacked_root(&config.vcs, &repo, &home);
        let Ok(entries) = fs::read_dir(&stacked) else {
            return Ok(());
        };
        let mut folders: Vec<(String, PathBuf)> = entries
            .flatten()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| {
                (
                    entry.file_name().to_string_lossy().into_owned(),
                    entry.path(),
                )
            })
            .collect();
        folders.sort_by(|left, right| left.0.cmp(&right.0));
        let vcs = GitVcs::new(&self.root).with_timeouts(&config.timeouts);
        let mut cuts = Vec::new();
        for (folder, tree) in folders {
            let copy = tree.join("openspec").join("changes").join(&folder);
            if !copy.is_dir() || self.lanes.contains_key(&folder) {
                continue;
            }
            if copy
                .join(".run")
                .join("regressed")
                .join("change.md")
                .exists()
            {
                continue;
            }
            let Ok(decision) = read_stack_cut(&vcs, &config.vcs, &repo, &home, &copy) else {
                continue;
            };
            if matches!(decision, StackCut::Wait) {
                continue;
            }
            self.start_cut_lane(&folder)?;
            cuts.push(folder);
        }
        started.extend(cuts);
        Ok(())
    }

    /// Starts one cut lane thread for a stacked approval folder.
    ///
    /// Implements: rust-loop/cut-starts
    fn start_cut_lane(&mut self, folder: &str) -> Result<(), PassError> {
        let handle = cut::spawn(CutJob {
            root: self.root.clone(),
            registry: self.registry,
            id: leading_id(folder),
            folder: folder.to_owned(),
            sender: self.sender.clone(),
        })
        .map_err(|error| PassError::Io {
            file: self.root.clone(),
            message: error.to_string(),
        })?;
        self.lanes.insert(folder.to_owned(), handle);
        Ok(())
    }

    /// Starts the autopilot lane when autopilot may plan and none is live.
    ///
    /// Implements: rust-loop/autopilot-starts
    fn start_autopilot(&mut self, config: &Config, holds: &Holds) -> Result<(), PassError> {
        if !config.autopilot.enabled
            || autopilot_blocker(config).is_some()
            || holds.autopilot_stop.is_some()
            || holds.starts_held()
            || self.lanes.contains_key(autopilot::FOLDER)
        {
            return Ok(());
        }
        let handle = autopilot::spawn(AutopilotJob {
            root: self.root.clone(),
            registry: self.registry,
            sender: self.sender.clone(),
        })
        .map_err(|error| PassError::Io {
            file: self.root.clone(),
            message: error.to_string(),
        })?;
        self.lanes.insert(autopilot::FOLDER.to_owned(), handle);
        Ok(())
    }

    /// Delivers the root's new events with a fresh registry.
    fn deliver(&self) -> DeliveryReport {
        let features = (self.registry)();
        deliver(&features, &self.root)
    }

    /// Takes every report sent since the last pass and ends its lane.
    fn take_lanes(&mut self) -> Vec<LaneReport> {
        self.drain_reports();
        let reports = std::mem::take(&mut self.reports);
        for report in &reports {
            if let Some(handle) = self.lanes.remove(&report.folder) {
                let _ = handle.join();
            }
            if self.landing.as_deref() == Some(report.folder.as_str()) {
                self.landing = None;
            }
        }
        reports
    }

    /// Appends every report the channel holds without blocking.
    fn drain_reports(&mut self) {
        while let Ok(report) = self.receiver.try_recv() {
            self.reports.push(report);
        }
    }

    /// Whether every live lane has sent a report.
    fn all_reported(&self) -> bool {
        self.lanes
            .keys()
            .all(|folder| self.reports.iter().any(|report| &report.folder == folder))
    }
}

/// Whether the schedule picked this candidate for the id it gave.
///
/// Implements: rust-loop/land-starts
fn chosen(candidate: &LandCandidate, id: &str) -> bool {
    land_next(std::slice::from_ref(candidate), false) == Some(id)
}

/// A folder's leading digits, or the whole name when it leads with none.
///
/// Implements: rust-loop/cut-starts
fn leading_id(folder: &str) -> String {
    let digits: String = folder.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        folder.to_owned()
    } else {
        digits
    }
}

/// Whether this pass's reaping left one change's task for adoption.
fn is_adoptable(adoptable: &[AdoptableLock], folder: &str, task: &str) -> bool {
    adoptable
        .iter()
        .filter(|lock| lock.folder == folder)
        .any(|lock| lock.task == task)
}

/// Gives the task a change starts next: its next task, or the task a running
/// lock names when the change waits on that lock.
fn next_scheduled_task(change: &crate::pass_input::PassChange) -> Option<String> {
    change
        .next_task
        .clone()
        .or_else(|| locked_task(&change.path))
}

/// Gives the first task a change's `.run/running` folder holds a lock for.
fn locked_task(change: &Path) -> Option<String> {
    let running = change.join(".run").join("running");
    let mut tasks: Vec<String> = fs::read_dir(running)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().is_some_and(|extension| extension == "pid") {
                path.file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
            } else {
                None
            }
        })
        .collect();
    tasks.sort();
    tasks.into_iter().next()
}
