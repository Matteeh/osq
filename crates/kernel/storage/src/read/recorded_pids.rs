//! Reading every pid osq records for a live run of a project.
//!
//! Implements: rust-storage/recorded-osq-pids

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_specs::parse_frontmatter;
use yaml_rust2::Yaml;

use super::change_files::read_change_files;
use super::watch::read_watch_state;

/// Reads every positive pid osq records for a live run of the project; never fails.
///
/// Implements: rust-storage/recorded-osq-pids
#[must_use]
pub fn read_recorded_pids(project_root: &Path, home: &Path, folders: &[PathBuf]) -> BTreeSet<u64> {
    let mut pids = BTreeSet::new();
    for folder in folders {
        recorded_in_folder(folder, &mut pids);
    }
    let state = read_watch_state(project_root, home);
    pids.extend(state.service.map(|record| record.pid));
    pids.extend(state.watcher.map(|record| record.pid));
    pids
}

/// Adds one change folder's lock and running planner pids to the set.
fn recorded_in_folder(folder: &Path, pids: &mut BTreeSet<u64>) {
    for lock in read_change_files(folder).locks {
        pids.extend(lock.pid.and_then(positive_pid));
    }
    pids.extend(plan_run_pid(folder));
}

/// A positive pid as a `u64`, or `None` when the number cannot name one.
fn positive_pid(pid: i64) -> Option<u64> {
    u64::try_from(pid).ok().filter(|pid| *pid > 0)
}

/// The pid of a `.run/plan-run.md` whose outcome is `running`, or `None`.
fn plan_run_pid(folder: &Path) -> Option<u64> {
    let text = fs::read_to_string(folder.join(".run").join("plan-run.md")).ok()?;
    let data = parse_frontmatter(&text).ok()?.data;
    let outcome = data.get(&Yaml::String(String::from("outcome")))?.as_str()?;
    if outcome != "running" {
        return None;
    }
    let pid = data.get(&Yaml::String(String::from("pid")))?.as_i64()?;
    positive_pid(pid)
}
