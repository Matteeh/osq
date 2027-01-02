//! The daily backup of a project's database.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

use osq_kernel_config::load_config;
use osq_kernel_storage::{BackupRule, back_up_state, day_of, is_state_in_database};
use osq_kernel_vcs::expand_home;

/// The last day this process looked at each project's backup.
static LOOKED: Mutex<BTreeMap<PathBuf, String>> = Mutex::new(BTreeMap::new());

/// Backs up the database of the project at `root`, the first time that this
/// process asks on a day. Gives a warning when that fails.
///
/// Implements: rust-loop/daily-backup
pub(super) fn back_up(root: &Path) -> Option<String> {
    if !is_state_in_database(root) {
        return None;
    }
    let now = SystemTime::now();
    let day = day_of(now);
    let last = LOOKED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(root.to_path_buf(), day.clone());
    if last.as_ref() == Some(&day) {
        return None;
    }
    let error = match load_config(root) {
        Ok(config) => {
            let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
            let folder = config.state.backup_dir.as_ref();
            let rule = BackupRule {
                folder: folder.map(|folder| expand_home(folder, &home)),
                keep: config.state.keep_backups,
            };
            back_up_state(root, &rule, now).err()?.to_string()
        }
        Err(error) => error.to_string(),
    };
    Some(format!("today's backup of the database failed: {error}"))
}
