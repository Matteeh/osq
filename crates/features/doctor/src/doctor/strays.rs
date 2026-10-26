//! Doctor's warning line for processes osq started that outlived their run.
//!
//! Only this module reads `/proc` and the recorded pids (ADR 023).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use osq_kernel_config::Config;
use osq_kernel_harnesses::{StrayRules, stray_check};
use osq_kernel_storage::read_recorded_pids;

use super::changes::{list_folders, real_root};

/// The folder the stray check reads a process table from.
const PROC_ROOT: &str = "/proc";

/// The temporary folder used when `TMPDIR` is unset or empty.
const DEFAULT_TEMP_DIR: &str = "/tmp";

/// Builds doctor's stray warning line, or none when no stray exists.
///
/// Implements: rust-doctor/doctor-stray-processes
pub(super) fn stray_line(
    root: &Path,
    config: &Config,
    env: &BTreeMap<String, String>,
) -> Option<String> {
    let folders = list_folders(&real_root(root), config);
    let paths = folders
        .iter()
        .map(|entry| entry.path.clone())
        .collect::<Vec<_>>();
    let home = env.get("HOME").map_or_else(PathBuf::new, PathBuf::from);
    let temp_dir = match env.get("TMPDIR") {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => PathBuf::from(DEFAULT_TEMP_DIR),
    };
    let recorded = read_recorded_pids(root, &home, &paths);
    let rules = StrayRules::for_project(
        root,
        Path::new(&config.vcs.worktree_root),
        &home,
        &temp_dir,
        recorded,
        config.timeouts.stale_lock.as_secs(),
    );
    stray_check(Path::new(PROC_ROOT), &rules).doctor_line()
}
