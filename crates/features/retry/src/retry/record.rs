//! Renaming the active markers into history and recording the retry.

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{Envelope, Event, RetryData};
use osq_kernel_config::Config;
use osq_kernel_storage::{ChangeState, EventStream, StateCopy, StateRecord};
use osq_kernel_vcs::{GitVcs, Vcs};

use super::args::CHANGE;
use super::marker::Failure;
use super::text;
use super::time;

/// Copies the record files an archive retry must put back if its commit fails.
///
/// Implements: rust-retry/archived-retry
pub(crate) fn snapshot(folder: &Path) -> StateCopy {
    let state = ChangeState::at(folder);
    let kept = state
        .last_kept(StateRecord::Dead(CHANGE))
        .max(state.last_kept(StateRecord::Regressed(CHANGE)))
        + 1;
    let name = format!("{CHANGE}.{kept}");
    state.copy(
        &[
            StateRecord::Regressed(CHANGE),
            StateRecord::Regressed(&name),
        ],
        &[EventStream::Change],
    )
}

/// The printed retry and the files the record retained.
pub(crate) struct Recorded {
    /// The text the retry prints.
    pub(crate) text: String,
    /// Each retained file relative to the change folder.
    pub(crate) retained: Vec<String>,
}

/// Retains each active marker, appends the `retry` event and builds the text.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when a marker cannot be
/// renamed or the event folder or file cannot be written.
///
/// Implements: rust-retry/retry-record
/// Implements: rust-retry/dead-reaction
pub(crate) fn record(
    folder: &Path,
    id: &str,
    target: &str,
    failure: &Failure,
    automatic: Option<bool>,
) -> Result<Recorded, FeatureError> {
    let mut records = Vec::new();
    if failure.has_regressed {
        records.push(StateRecord::Regressed(target));
    }
    if failure.has_dead {
        records.push(StateRecord::Dead(target));
    }
    if target != CHANGE && failure.has_regressed {
        records.push(StateRecord::Done(target));
    }
    let attempt = failure.ordinal + 1;
    let event = Event::Retry(RetryData {
        target: target.to_owned(),
        reason: failure.reason,
        attempt,
        automatic,
    });
    let retained = keep(folder, target, &records, failure.ordinal, event)?;
    let text = text::retried(id, target, failure.reason.as_str(), attempt, &retained);
    Ok(Recorded { text, retained })
}

/// Keeps `records` as `ordinal`, appends `event` and gives the kept paths.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when a record cannot be
/// moved or the event cannot be written.
///
/// Implements: rust-retry/retry-record
/// Implements: rust-retry/scope-recertification
pub(crate) fn keep(
    folder: &Path,
    target: &str,
    records: &[StateRecord<'_>],
    ordinal: u64,
    event: Event,
) -> Result<Vec<String>, FeatureError> {
    ChangeState::at(folder)
        .keep(records, ordinal, EventStream::of(target), &envelope(event))
        .map_err(|_| text::failed(format!("cannot keep the records of {target}")))
}

/// Commits an archived retry's marker, event and retained files.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when a path cannot be
/// read from `HEAD`, when `vcs.author` is absent, or when the commit fails;
/// a failed commit restores and restages every path first.
///
/// Implements: rust-retry/archived-retry
pub(crate) fn commit(
    tree: &Path,
    folder: &Path,
    id: &str,
    config: &Config,
    retained: &[String],
) -> Result<(), FeatureError> {
    let vcs = GitVcs::new(tree).with_timeouts(&config.timeouts);
    let Some(author) = config.vcs.author.as_deref() else {
        return Err(text::failed(
            "vcs.author is required when vcs.enabled is true",
        ));
    };
    let files = commit_files(tree, folder, retained);
    let refs: Vec<&str> = files.iter().map(String::as_str).collect();
    let earlier = files
        .iter()
        .map(|path| vcs.show("HEAD", path))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| text::failed(error.to_string()))?;
    match vcs.commit(&refs, &format!("osq: {id} land retry"), author) {
        Ok(_) => Ok(()),
        Err(error) => {
            restore_all(tree, &files, &earlier);
            let _ = vcs.stage(&refs);
            Err(text::commit_failed(&error.to_string()))
        }
    }
}

/// The active marker, the change event and every retained file.
///
/// Implements: rust-retry/archived-retry
fn commit_files(tree: &Path, folder: &Path, retained: &[String]) -> Vec<String> {
    let change = relative(tree, folder);
    let mut files = vec![
        StateRecord::Regressed(CHANGE).path_in(&change),
        EventStream::Change.path_in(&change),
    ];
    for path in retained {
        let full = match StateRecord::at(path) {
            Some(record) => record.path_in(&change),
            None => format!("{change}/{path}"),
        };
        files.push(full);
    }
    files
}

/// Puts each file back as `HEAD` holds it, removing one `HEAD` lacks.
///
/// Implements: rust-retry/archived-retry
fn restore_all(tree: &Path, files: &[String], earlier: &[Option<String>]) {
    for (path, text) in files.iter().zip(earlier) {
        let target = tree.join(path);
        match text {
            Some(text) => {
                if let Some(parent) = target.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::write(&target, text);
            }
            None => {
                let _ = fs::remove_file(&target);
            }
        }
    }
}

/// `path` relative to `base`, with `/` separators.
///
/// Implements: rust-retry/retry-record
/// Implements: rust-retry/archived-retry
fn relative(base: &Path, path: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// `event` stamped with the current time.
///
/// Implements: rust-retry/retry-record
/// Implements: rust-retry/dead-reaction
pub(crate) fn envelope(event: Event) -> Envelope {
    Envelope {
        timestamp: time::format_utc(time::now_ms()),
        event,
    }
}

/// The failed error for a path that could not be written.
///
/// Implements: rust-retry/retry-record
pub(crate) fn write_error(path: &Path, error: &std::io::Error) -> FeatureError {
    text::failed(format!("cannot write {}: {error}", path.display()))
}
