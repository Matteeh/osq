//! The inbox's one needs-you item for processes osq started that outlived their run.
//!
//! Only this module reads the process table and recorded pids (ADR 023).

use std::path::{Path, PathBuf};

use osq_kernel_config::Config;
use osq_kernel_harnesses::{StrayRules, stray_check};
use osq_kernel_storage::read_recorded_pids;

use super::needs::{Item, Kind};

/// The folder the stray check reads a process table from when none was set.
const PROC_ROOT: &str = "/proc";

/// The temporary folder used when `TMPDIR` is unset or empty.
const DEFAULT_TEMP_DIR: &str = "/tmp";

/// Builds the inbox's stray item, or none when the check finds no stray.
///
/// Implements: rust-inbox/stray-processes-item
pub(crate) fn item(
    root: &Path,
    config: &Config,
    folders: &[PathBuf],
    home: Option<&Path>,
    proc_root: Option<&Path>,
) -> Option<Item> {
    let home = home.unwrap_or(Path::new(""));
    let temp_dir = temp_dir();
    let recorded = read_recorded_pids(root, home, folders);
    let rules = StrayRules::for_project(
        root,
        Path::new(&config.vcs.worktree_root),
        home,
        &temp_dir,
        recorded,
        config.timeouts.stale_lock.as_secs(),
    );
    let count = stray_check(proc_root.unwrap_or(Path::new(PROC_ROOT)), &rules).count();
    if count == 0 {
        return None;
    }
    Some(Item::new(
        "",
        "",
        None,
        Kind::StrayProcesses { count },
        String::from("osq doctor"),
    ))
}

/// The folder `TMPDIR` names, or the Linux default when it is unset or empty.
fn temp_dir() -> PathBuf {
    match std::env::var("TMPDIR") {
        Ok(value) if !value.is_empty() => PathBuf::from(value),
        _ => PathBuf::from(DEFAULT_TEMP_DIR),
    }
}
