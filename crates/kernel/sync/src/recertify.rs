//! Rewriting and staging the done markers an active sync recertifies.

use std::path::Path;

use osq_core::event::{Envelope, Event, RecertificationData, RecertificationOutcome};
use osq_kernel_storage::{
    ChangeState, DoneScope, EventStream, ScopeHash, StateCopy, StateRecord, differing_scope_paths,
    refresh_done_marker, task_scope_hash,
};
use osq_kernel_vcs::{GitVcs, Vcs};
use serde_json::json;

use super::active::Picked;
use super::stop::Stop;
use super::time;

/// Copies of the files a recertification overwrote, kept so a stop can restore them.
pub(crate) type Backups = Vec<StateCopy>;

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
    let state = ChangeState::at(change);
    for task in tasks {
        let Some(recorded) = task.recorded.as_ref() else {
            continue;
        };
        let current = task_scope_hash(worktree, &task.scope);
        if current.hash == recorded.scope_hash {
            continue;
        }
        let done = StateRecord::Done(&task.id);
        let events = EventStream::Task(&task.id);
        backups.push(state.copy(&[done], &[events]));
        let now = time::format_utc(time::now_ms());
        refresh_done_marker(change, &task.id, &recorded.scope_hash, &current, &now)
            .map_err(|error| Stop::failed(error.to_string()))?;
        append_event(change, events, task, recorded, &current)?;
        let paths = [done.path_in(change_rel), events.path_in(change_rel)];
        let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
        vcs.stage(&refs).map_err(|error| Stop::vcs(&error))?;
    }
    Ok(())
}

/// Appends one automatic `recertification` event for the task.
///
/// Implements: rust-land/active-sync-recertification
fn append_event(
    change: &Path,
    stream: EventStream<'_>,
    task: &Picked,
    recorded: &DoneScope,
    current: &ScopeHash,
) -> Result<(), Stop> {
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
    ChangeState::at(change)
        .append_event(stream, &envelope)
        .map_err(|error| Stop::failed(error.to_string()))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;

    use osq_kernel_storage::{ChangeState, DoneScope, EventStream, ScopeHash, StateRecord};
    use osq_kernel_vcs::GitVcs;

    /// Proves a recertification copies, rewrites and records the done task.
    ///
    /// Covers: rust-land/sync-recertifies-a-done-task
    #[test]
    fn run_refreshes_the_done_marker_and_appends_its_event() {
        let folder =
            std::env::temp_dir().join(format!("osq-sync-recertify-run-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the scratch folder is created");
        let state = ChangeState::at(&folder);
        let before = "---\nscope_hash: sha256:a\n---\n";
        state
            .write(StateRecord::Done("1"), before)
            .expect("the done marker is written");
        let task = super::Picked {
            id: "1".to_owned(),
            verify: "true".to_owned(),
            scope: Vec::new(),
            recorded: Some(DoneScope {
                scope_hash: "sha256:a".to_owned(),
                scope_files: BTreeMap::new(),
            }),
        };
        let mut backups = Vec::new();

        let result = super::run(
            &GitVcs::new(&folder),
            &folder,
            &folder,
            "openspec/changes/001-alpha-orders",
            &[task],
            &mut backups,
        );

        assert!(result.is_err(), "the folder is not a git worktree");
        assert_eq!(1, backups.len());
        let after = state
            .read(StateRecord::Done("1"))
            .expect("the done marker reads");
        assert_ne!(before, after);
        assert!(
            state.events(EventStream::Task("1")).is_some(),
            "the recertification event is appended"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// Proves a recertification appends its automatic event.
    ///
    /// Covers: rust-sync/options-chosen-by-the-caller
    #[test]
    fn appends_the_recertification_event() {
        let folder =
            std::env::temp_dir().join(format!("osq-sync-recertify-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the scratch folder is created");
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

        super::append_event(&folder, EventStream::Task("1"), &task, &recorded, &current)
            .expect("the event is appended");

        let text = ChangeState::at(&folder)
            .events(EventStream::Task("1"))
            .expect("the event file reads");
        assert!(text.contains("\"type\":\"recertification\""), "{text}");
        let _ = fs::remove_dir_all(&folder);
    }
}
