//! Sealing a steered change, appending its `approved` event and committing it.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{ApprovedData, Envelope, Event};
use osq_kernel_config::Config;
use osq_kernel_storage::{
    ChangeEntry, ChangeSnapshot, ChangeState, ChangeTree, EventStream, StateRecord,
    change_folder_seal,
};
use osq_kernel_vcs::{GitVcs, Vcs};

use super::steering::Trigger;
use super::{failed, text, worktree};
use crate::reject::time;

/// Approves a steered change in its worktree, or in place with git off.
///
/// # Errors
///
/// Returns a `Failed` error with the command `approve` when the seal, marker
/// or event cannot be written, when a worktree approval has no author, and
/// with the commit failure's text when the worktree commit fails and does not
/// land; that failure puts the previous seal and event file back.
///
/// Implements: rust-approve/steered-approval
pub(crate) fn approve(
    entry: &ChangeEntry,
    snapshot: &ChangeSnapshot,
    triggers: &[Trigger],
    config: &Config,
    repo: Option<&Path>,
    tree: Option<&ChangeTree>,
) -> Result<String, FeatureError> {
    let worktree = tree
        .filter(|tree| tree.folder.is_some())
        .map(|tree| tree.root.as_path());
    let seal = change_folder_seal(&entry.path).map_err(|error| failed(&error.to_string()))?;
    if worktree.is_some() && config.vcs.author.is_none() {
        return Err(failed("vcs.author is required when vcs.enabled is true"));
    }
    let state = ChangeState::at(&entry.path);
    let saved = state.copy(&[StateRecord::Approval], &[EventStream::Change]);
    state
        .write_with_event(
            StateRecord::Approval,
            &format!("{}\n", seal.as_str()),
            EventStream::Change,
            &approved_event(seal.as_str(), triggers),
        )
        .map_err(|error| {
            failed(&format!(
                "cannot write the approval of {}: {error}",
                entry.folder
            ))
        })?;
    if let Some((worktree, checkout)) = worktree.zip(repo)
        && let Err(error) = worktree::commit_recorded(checkout, worktree, &entry.folder, config)
        && !landed(worktree, &entry.folder, seal.as_str(), config)
    {
        state.put_back(&saved);
        return Err(failed(&text::commit_failed(
            worktree,
            &entry.folder,
            &error,
        )));
    }
    let continues = continues_from(snapshot);
    Ok(text::steered(
        &entry.folder,
        seal.as_str(),
        worktree,
        continues.as_deref(),
    ))
}

/// The first task without a done marker or with a regressed marker.
///
/// Implements: rust-approve/steered-approval
pub(super) fn continues_from(snapshot: &ChangeSnapshot) -> Option<String> {
    snapshot
        .tasks
        .iter()
        .find(|task| !task.done || task.markers.regressed.is_some())
        .map(|task| task.id.to_string())
}

/// Whether HEAD holds `seal` at the change folder's approval record.
///
/// Implements: rust-approve/steered-approval
fn landed(worktree: &Path, folder: &str, seal: &str, config: &Config) -> bool {
    let path = StateRecord::Approval.path_in(&format!("openspec/changes/{folder}"));
    GitVcs::new(worktree)
        .with_timeouts(&config.timeouts)
        .show("HEAD", &path)
        .is_ok_and(|text| text.is_some_and(|text| text.trim() == seal.trim()))
}

/// The `approved` event naming the seal and each trigger's target.
fn approved_event(seal: &str, triggers: &[Trigger]) -> Envelope {
    let targets = triggers
        .iter()
        .map(|trigger| trigger.target.clone())
        .collect();
    Envelope {
        timestamp: time::now(),
        event: Event::Approved(ApprovedData {
            hash: seal.to_owned(),
            targets,
            plan_edited_at: None,
        }),
    }
}

/// Appends one `approved` event naming the seal and each trigger's target.
///
/// Implements: rust-approve/steered-approval
pub(super) fn append_event(
    folder: &Path,
    seal: &str,
    triggers: &[Trigger],
) -> Result<(), FeatureError> {
    append_envelope(folder, &approved_event(seal, triggers))
}

/// Appends one `approved` event with the time now to the change's stream.
///
/// Implements: rust-approve/steered-approval
/// Implements: rust-approve/approval-time
pub(super) fn append(folder: &Path, data: ApprovedData) -> Result<(), FeatureError> {
    let envelope = Envelope {
        timestamp: time::now(),
        event: Event::Approved(data),
    };
    append_envelope(folder, &envelope)
}

/// Appends one event envelope to the change's stream.
fn append_envelope(folder: &Path, envelope: &Envelope) -> Result<(), FeatureError> {
    let path = EventStream::Change.path_in(&folder.to_string_lossy());
    ChangeState::at(folder)
        .append_event(EventStream::Change, envelope)
        .map_err(|error| write_error(&path, &error))
}

/// The failed error for a path that could not be written.
///
/// Implements: rust-approve/steered-approval
fn write_error(path: &str, error: &std::io::Error) -> FeatureError {
    failed(&format!("cannot write {path}: {error}"))
}
