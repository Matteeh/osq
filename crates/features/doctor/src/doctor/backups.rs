//! Doctor's line about the backups of a project's database.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use osq_kernel_config::Config;
use osq_kernel_storage::{BackupRule, backup_folder};
use osq_kernel_vcs::expand_home;

/// Builds doctor's `backups` line when a database keeps the project's state.
///
/// Implements: rust-doctor/doctor-backups-check
pub(super) fn backups_line(root: &Path, config: &Config) -> Option<String> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let mut rule = BackupRule {
        folder: None,
        keep: config.state.keep_backups,
    };
    let next_to_it = backup_folder(root, &rule)?;
    let set = config.state.backup_dir.as_ref();
    rule.folder = set.map(|folder| expand_home(folder, &home));
    let folder = backup_folder(root, &rule)?;
    Some(if disk_of(&folder) == disk_of(&next_to_it) {
        "[warn] backups: they are on the disk that holds the database; set state.backupDir in osq.toml to a folder on another disk".to_owned()
    } else {
        format!("[ok] backups: {}", folder.display())
    })
}

/// The number of the disk that holds `path`, or will once it is there.
fn disk_of(path: &Path) -> Option<u64> {
    path.ancestors()
        .find_map(|folder| fs::metadata(folder).ok())
        .map(|found| found.dev())
}
