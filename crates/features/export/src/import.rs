//! Copying a project's state files into a new database.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};

use osq_kernel_storage::{
    ChangeEntry, ChangeState, ImportCount, Location, StateRecord, import_state,
    is_state_in_database, read_watch_state,
};

use crate::changes;
use crate::export::plural;

/// Copies the state of the project at `root` into a new database under the
/// home folder, returning what was copied and what to do next.
///
/// # Errors
///
/// Returns why the project cannot move now, or the file the copy stopped at.
///
/// Implements: rust-export/import-command
pub(crate) fn run(root: &Path) -> Result<String, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or("HOME is not set, and the database belongs in ~/.osq")?;
    refuse(root, &home)?;
    let id = new_id(root);
    let file = home.join(".osq/projects").join(&id).join("osq.db");
    let count = import_state(root, &file).map_err(|error| format!("nothing was moved: {error}"))?;
    Ok(summary(count, &file, &id))
}

/// Refuses while something could still write a file of the project's state, or
/// when a change has its state outside the project's folder.
fn refuse(root: &Path, home: &Path) -> Result<(), String> {
    if is_state_in_database(root) {
        return Err("a database keeps this project's state already".to_owned());
    }
    let watch = read_watch_state(root, home);
    let service = watch.service.map(|record| record.pid);
    if let Some(pid) = service.or(watch.watcher.map(|record| record.pid)) {
        return Err(format!(
            "a watcher runs for this project (pid {pid}); stop it with osq watch --stop"
        ));
    }
    let listed = changes::list(root)?;
    match listed.iter().find(|change| is_under_way(root, change)) {
        Some(change) => Err(format!(
            "{} is under way; land it, or reject it",
            change.folder
        )),
        None => Ok(()),
    }
}

/// Whether `change` is approved or running, or waits to be landed.
fn is_under_way(root: &Path, change: &ChangeEntry) -> bool {
    let is_outside = !change.path.starts_with(root.join("openspec/changes"));
    let is_approved = change.location == Location::Active
        && ChangeState::at(&change.path).has(StateRecord::Approval);
    is_outside || is_approved
}

/// A new database's id: the project's folder name, for whoever reads it, and
/// a random part, so that no other project has it.
fn new_id(root: &Path) -> String {
    let name: String = root
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
        .chars()
        .map(|letter| {
            if letter.is_ascii_alphanumeric() {
                letter
            } else {
                '-'
            }
        })
        .collect();
    let random = RandomState::new().build_hasher().finish();
    format!("{name}-{random:016x}")
}

/// What `import` prints.
fn summary(count: ImportCount, file: &Path, id: &str) -> String {
    format!(
        "Copied {} {} and {} {} to {}\n\
         Every file came back as it was. osq still uses the files.\n\n\
         To move the project, add this to osq.toml before anything else changes:\n\n\
         [state]\ndatabase = \"{id}\"\n",
        count.changes,
        plural(count.changes, "change", "changes"),
        count.files,
        plural(count.files, "file", "files"),
        file.display(),
    )
}
