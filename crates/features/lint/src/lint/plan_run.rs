//! Finishing a planner's plan-run record and recording the lint result.
//!
//! The record's `at` and the event's timestamp come from this module's clock,
//! which the tests include directly so the fixed UTC form is proven.

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use osq_core::FeatureError;
use osq_core::event::{
    AutoSteerOutcome, Envelope, Event, PlanLintOutcome, PlanLintedData, event_line,
};
use osq_kernel_storage::{PlanRunRecord, append_line, change_folder_seal, write_plan_run};

/// The command name the reaction's failures are reported under.
const LINT: &str = "lint";

/// Writes the finished plan-run record, then appends the `plan_linted` event.
///
/// `errors` are the error findings' messages, in the order lint reports them.
///
/// # Errors
///
/// Returns a `Failed` error for the command `lint` when the seal, the record or
/// the event cannot be written.
///
/// Implements: rust-lint/plan-run-lint-reaction
pub(crate) fn finish(
    change: &Path,
    changed: &[String],
    errors: &[String],
    now_ms: i64,
) -> Result<(), FeatureError> {
    let outcome = if errors.is_empty() {
        PlanLintOutcome::Ready
    } else {
        PlanLintOutcome::LintRed
    };
    let seal = change_folder_seal(change).map_err(|error| failed(error.to_string()))?;
    let record = PlanRunRecord {
        outcome: auto_outcome(outcome),
        changed: changed.to_vec(),
        at: format_utc(now_ms),
        pid: None,
        hash: Some(seal.as_str().to_owned()),
        detail: detail(errors),
    };
    write_plan_run(change, &record).map_err(|error| failed(error.to_string()))?;
    append_linted(change, outcome, errors, now_ms)
}

/// The auto-steer outcome a lint outcome leaves in the record.
///
/// Implements: rust-lint/plan-run-lint-reaction
fn auto_outcome(outcome: PlanLintOutcome) -> AutoSteerOutcome {
    match outcome {
        PlanLintOutcome::Ready => AutoSteerOutcome::Ready,
        PlanLintOutcome::LintRed => AutoSteerOutcome::LintRed,
    }
}

/// The record's body: one `- <message>` line per error, unsorted.
///
/// Implements: rust-lint/plan-run-lint-reaction
fn detail(errors: &[String]) -> Option<String> {
    if errors.is_empty() {
        return None;
    }
    Some(
        errors
            .iter()
            .map(|message| format!("- {message}"))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// Appends one `plan_linted` event to the change folder's change stream.
///
/// Implements: rust-lint/plan-run-lint-reaction
fn append_linted(
    change: &Path,
    outcome: PlanLintOutcome,
    errors: &[String],
    now_ms: i64,
) -> Result<(), FeatureError> {
    let path = change.join(".run").join("events").join("change.jsonl");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| failed(error.to_string()))?;
    }
    let envelope = Envelope {
        timestamp: format_utc(now_ms),
        event: Event::PlanLinted(PlanLintedData {
            outcome,
            errors: errors.to_vec(),
        }),
    };
    append_line(&path, &event_line(&envelope)).map_err(|error| failed(error.to_string()))
}

/// Builds the failed error for a record or event that cannot be written.
///
/// Implements: rust-lint/plan-run-lint-reaction
fn failed(message: String) -> FeatureError {
    FeatureError::failed(LINT, message)
}

/// The current time as epoch milliseconds.
///
/// Implements: rust-lint/plan-run-lint-reaction
pub(crate) fn now_ms() -> i64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
}

/// Writes epoch milliseconds as `YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC.
///
/// Implements: rust-lint/plan-run-lint-reaction
pub(crate) fn format_utc(ms: i64) -> String {
    let seconds = ms.div_euclid(1000);
    let millis = ms.rem_euclid(1000);
    let days = seconds.div_euclid(86_400);
    let day_seconds = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = day_seconds / 3_600;
    let minute = (day_seconds % 3_600) / 60;
    let second = day_seconds % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

/// Turns days since the Unix epoch into a proleptic Gregorian date.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = if month <= 2 { year + 1 } else { year };
    (year, month, day)
}
