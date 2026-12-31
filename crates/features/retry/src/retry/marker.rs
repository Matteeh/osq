//! Reading the active failure markers and the reason a retry carries.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::FailureReason;
use osq_kernel_specs::parse_frontmatter;
use osq_kernel_storage::{ChangeState, StateRecord};

use super::args::CHANGE;
use super::text;

/// The active failure facts one retry needs after every refusal passed.
pub(crate) struct Failure {
    /// The reason the highest-precedence active marker gives.
    pub(crate) reason: FailureReason,
    /// One more than the highest retained attempt, shared by both markers.
    pub(crate) ordinal: u64,
    /// Whether the dead record is active.
    pub(crate) has_dead: bool,
    /// Whether the regressed record is active.
    pub(crate) has_regressed: bool,
}

/// Reads the active markers, their reason and the next retained ordinal.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when neither marker is
/// active, when a marker cannot be read, or when its reason is not one osq
/// knows.
///
/// Implements: rust-retry/retry-refusals
pub(crate) fn read(
    folder: &Path,
    folder_name: &str,
    target: &str,
) -> Result<Failure, FeatureError> {
    let state = ChangeState::at(folder);
    let dead = StateRecord::Dead(target);
    let regressed = StateRecord::Regressed(target);
    let has_dead = target != CHANGE && state.has(dead);
    let has_regressed = state.has(regressed);
    if !has_dead && !has_regressed {
        return Err(text::no_marker(target, folder_name));
    }
    let (record, fallback) = if has_regressed {
        (regressed, "regressed")
    } else {
        (dead, "dead")
    };
    let reason_text = marker_reason(&state, folder, record, fallback)?;
    let reason = FailureReason::ALL
        .iter()
        .copied()
        .find(|reason| reason.as_str() == reason_text)
        .ok_or_else(|| text::unknown_reason(&reason_text))?;
    let ordinal = state.last_kept(dead).max(state.last_kept(regressed)) + 1;
    Ok(Failure {
        reason,
        ordinal,
        has_dead,
        has_regressed,
    })
}

/// The done marker facts a recertification needs.
pub(crate) struct Recertified {
    /// The scope hash the done marker recorded.
    pub(crate) recorded_hash: String,
}

/// Picks a task scope regression whose done marker records a scope hash.
///
/// Implements: rust-retry/scope-recertification
pub(crate) fn recertification(
    folder: &Path,
    target: &str,
    failure: &Failure,
) -> Option<Recertified> {
    let recertifiable = target != CHANGE
        && failure.has_regressed
        && !failure.has_dead
        && failure.reason == FailureReason::ScopeRegression;
    if !recertifiable {
        return None;
    }
    let text = ChangeState::at(folder).read(StateRecord::Done(target))?;
    let recorded_hash = frontmatter_text(&text, "scope_hash")?;
    if recorded_hash.is_empty() {
        return None;
    }
    Some(Recertified { recorded_hash })
}

/// The reason text of one marker, or its fallback when it has none.
///
/// Implements: rust-retry/retry-refusals
fn marker_reason(
    state: &ChangeState,
    folder: &Path,
    record: StateRecord<'_>,
    fallback: &str,
) -> Result<String, FeatureError> {
    let text = state.read(record).ok_or_else(|| {
        text::failed(format!(
            "cannot read {}",
            folder.join(record.path()).display()
        ))
    })?;
    let reason = frontmatter_text(&text, "reason")
        .map(|reason| reason.trim().to_owned())
        .filter(|reason| !reason.is_empty())
        .unwrap_or_else(|| fallback.to_owned());
    Ok(reason)
}

/// A string frontmatter field, or none without one that parses.
///
/// Implements: rust-retry/retry-refusals
fn frontmatter_text(text: &str, key: &str) -> Option<String> {
    let frontmatter = parse_frontmatter(text).ok()?;
    frontmatter
        .data
        .iter()
        .find(|(name, _)| name.as_str() == Some(key))
        .and_then(|(_, value)| value.as_str())
        .map(str::to_owned)
}
