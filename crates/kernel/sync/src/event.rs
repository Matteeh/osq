//! Appending the sync's `synced` event.

use std::path::Path;
use std::time::Instant;

use osq_core::event::{Envelope, Event, SyncedData};
use osq_kernel_storage::{ChangeState, EventStream};
use osq_kernel_vcs::{GitVcs, Vcs};

use super::{stop::Stop, time};

/// Appends and stages the `synced` event, then gives nothing.
///
/// `change` is the change folder and `change_rel` its worktree-relative path.
///
/// # Errors
///
/// Returns a `sync_failed` stop when the event or its staging fails.
///
/// Implements: rust-land/land-sync
pub(crate) fn synced(
    vcs: &GitVcs,
    change: &Path,
    change_rel: &str,
    default_branch: &str,
    commits: u64,
    start: Instant,
) -> Result<(), Stop> {
    let duration = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
    let data = SyncedData {
        default_branch: default_branch.to_owned(),
        commits,
        duration: serde_json::Number::from(duration),
    };
    let envelope = Envelope {
        timestamp: time::format_utc(time::now_ms()),
        event: Event::Synced(data),
    };
    ChangeState::at(change)
        .append_event(EventStream::Change, &envelope)
        .map_err(|error| Stop::failed(error.to_string()))?;
    let relative = EventStream::Change.path_in(change_rel);
    vcs.stage(&[relative.as_str()])
        .map_err(|error| Stop::vcs(&error))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::Instant;

    use osq_kernel_storage::{ChangeState, EventStream};
    use osq_kernel_vcs::GitVcs;

    /// Proves a sync appends its `synced` event before staging it.
    ///
    /// Covers: rust-sync/sync-outcomes
    #[test]
    fn appends_the_synced_event_before_staging() {
        let folder = std::env::temp_dir().join(format!("osq-sync-event-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the scratch folder is created");

        let result = super::synced(
            &GitVcs::new(&folder),
            &folder,
            "openspec/changes/archive/001-alpha",
            "main",
            1,
            Instant::now(),
        );

        assert!(
            result.is_err(),
            "a folder that is not a git worktree cannot stage the event"
        );
        let text = ChangeState::at(&folder)
            .events(EventStream::Change)
            .expect("the event is appended before staging");
        assert!(text.contains("\"type\":\"synced\""), "{text}");
        let _ = fs::remove_dir_all(&folder);
    }
}
