//! Rewriting and staging the done markers an active sync recertifies.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::{Envelope, Event, RecertificationData, RecertificationOutcome, event_line};
use osq_kernel_storage::{
    append_line, differing_scope_paths, refresh_done_marker, task_scope_hash,
};
use osq_kernel_vcs::{GitVcs, Vcs};
use serde_json::json;

use super::active::Picked;
use super::stop::Stop;
use super::{files, time};

/// One file a recertification overwrote, kept so a stop can restore it.
pub(crate) type Backups = Vec<(PathBuf, Option<Vec<u8>>)>;

/// Recertifies each kept task whose merged-tree scope differs from its marker.
///
/// # Errors
///
/// Returns a `sync_failed` stop when a marker cannot be rewritten or staged.
///
/// Implements: rust-land/active-sync-recertification
pub(crate) fn run(
    vcs: &GitVcs,
    worktree: &Path,
    change: &Path,
    change_rel: &str,
    tasks: &[Picked],
    backups: &mut Backups,
) -> Result<(), Stop> {
    for task in tasks {
        let Some(recorded) = task.recorded.as_ref() else {
            continue;
        };
        let current = task_scope_hash(worktree, &task.scope);
        if current.hash == recorded.scope_hash {
            continue;
        }
        let done = change.join(".run").join("done").join(&task.id);
        let events = change
            .join(".run")
            .join("events")
            .join(format!("{}.jsonl", task.id));
        keep(backups, &done);
        keep(backups, &events);
        let now = time::format_utc(time::now_ms());
        refresh_done_marker(change, &task.id, &recorded.scope_hash, &current, &now)
            .map_err(|error| Stop::failed(error.to_string()))?;
        append_event(&events, task, recorded, &current)?;
        let paths = [
            format!("{change_rel}/.run/done/{}", task.id),
            format!("{change_rel}/.run/events/{}.jsonl", task.id),
        ];
        let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
        vcs.stage(&refs).map_err(|error| Stop::vcs(&error))?;
    }
    Ok(())
}

/// Remembers one file's bytes once, before the sync overwrites it.
///
/// Implements: rust-land/active-sync-recertification
fn keep(backups: &mut Backups, path: &Path) {
    if backups.iter().any(|(kept, _)| kept == path) {
        return;
    }
    backups.push((path.to_path_buf(), files::read(path)));
}

/// Appends one automatic `recertification` event for the task.
///
/// Implements: rust-land/active-sync-recertification
fn append_event(
    path: &Path,
    task: &Picked,
    recorded: &osq_kernel_storage::DoneScope,
    current: &osq_kernel_storage::ScopeHash,
) -> Result<(), Stop> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| Stop::failed(error.to_string()))?;
    }
    let differing = differing_scope_paths(&recorded.scope_files, current);
    let attribution = differing
        .iter()
        .map(|entry| json!({"path": entry, "attribution": "sync"}))
        .collect();
    let data = RecertificationData {
        task: task.id.clone(),
        outcome: RecertificationOutcome::Passed,
        differing_paths: differing,
        attribution: serde_json::Value::Array(attribution),
        command: task.verify.clone(),
        exit_code: 0,
        output: None,
        timed_out: false,
        recorded_hash: recorded.scope_hash.clone(),
        current_hash: current.hash.clone(),
        attempt: None,
        reason: None,
        automatic: Some(true),
    };
    let envelope = Envelope {
        timestamp: time::format_utc(time::now_ms()),
        event: Event::Recertification(data),
    };
    append_line(path, &event_line(&envelope)).map_err(|error| Stop::failed(error.to_string()))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;

    use osq_kernel_storage::{DoneScope, ScopeHash};

    /// Proves a recertification appends its automatic event.
    ///
    /// Covers: rust-sync/options-chosen-by-the-caller
    #[test]
    fn appends_the_recertification_event() {
        let folder =
            std::env::temp_dir().join(format!("osq-sync-recertify-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the scratch folder is created");
        let path = folder.join(".run/events/1.jsonl");
        let task = super::Picked {
            id: "1".to_owned(),
            verify: "true".to_owned(),
            scope: Vec::new(),
            recorded: None,
        };
        let recorded = DoneScope {
            scope_hash: "sha256:a".to_owned(),
            scope_files: BTreeMap::new(),
        };
        let current = ScopeHash {
            hash: "sha256:b".to_owned(),
            files: Vec::new(),
        };

        super::append_event(&path, &task, &recorded, &current).expect("the event is appended");

        let text = fs::read_to_string(&path).expect("the event file reads");
        assert!(text.contains("\"type\":\"recertification\""), "{text}");
        let _ = fs::remove_dir_all(&folder);
    }
}
