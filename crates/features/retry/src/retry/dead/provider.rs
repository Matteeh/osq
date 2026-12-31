//! The budget and the hold a provider outage gets.

use std::cmp::Ordering;
use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_config::Gates;
use osq_kernel_storage::{ChangeState, StateRecord, read_usage_pause, timestamp_ms};

use super::stream::Stream;
use super::{super::record, super::time};

/// Whether the provider budget has a retry left at or after the cutoff.
///
/// Implements: rust-retry/provider-retry
pub(super) fn may_retry(stream: &Stream, cutoff: Option<&str>, gates: &Gates) -> bool {
    stream.provider(cutoff) < gates.provider_retries
}

/// Writes the wait as a pause the loop reads, unless a later pause exists.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when the pause cannot be
/// written.
///
/// Implements: rust-retry/provider-retry
pub(super) fn hold(
    change: &Path,
    task: &str,
    dead_at: &str,
    gates: &Gates,
) -> Result<(), FeatureError> {
    let Some(dead_ms) = timestamp_ms(dead_at) else {
        return Ok(());
    };
    let delay = i64::try_from(gates.provider_retry_delay.as_millis()).unwrap_or(i64::MAX);
    let until_ms = dead_ms.saturating_add(delay);
    if time::now_ms().cmp(&until_ms) != Ordering::Less {
        return Ok(());
    }
    let until = time::format_utc(until_ms);
    if covered(change, until_ms) {
        return Ok(());
    }
    let pause = StateRecord::Pause;
    ChangeState::at(change)
        .write(pause, &content(task, &until))
        .map_err(|error| record::write_error(&change.join(pause.path()), &error))
}

/// Whether the folder's pause already lasts at least until `until_ms`.
///
/// Implements: rust-retry/provider-retry
fn covered(change: &Path, until_ms: i64) -> bool {
    read_usage_pause(change)
        .and_then(|record| timestamp_ms(&record.until))
        .is_some_and(|at| at.cmp(&until_ms) != Ordering::Less)
}

/// The bytes the pause record holds for a provider wait.
///
/// Implements: rust-retry/provider-retry
fn content(task: &str, until: &str) -> String {
    format!(
        "---\ntask: \"{task}\"\nuntil: \"{until}\"\nsource: \"wait\"\n---\nprovider unavailable\n"
    )
}
