//! Writing report counts as TypeScript's text or its sorted JSON members.
//!
//! Implements: rust-report/report-summary

use serde_json::Value;

use super::Report;
use super::{blocks, coverage, history_json, history_text, sizes_text, validation};

/// Writes the header, `Specs Summary:`, `Now:`, `History:`, `Validation:`
/// and `Coverage:` sections.
///
/// Implements: rust-report/report-summary
/// Implements: rust-report/report-history
/// Implements: rust-report/report-history-blocks
/// Implements: rust-report/report-sizes
/// Implements: rust-report/report-validation
/// Implements: rust-report/report-coverage
pub(crate) fn text(report: &Report) -> String {
    let counts = &report.counts;
    let history = &report.history;
    let mut text = format!(
        concat!(
            "osq Delivery Metrics Report\n",
            "\n",
            "Specs Summary:\n",
            "  Total specs: {total_specs} ({active_specs} active, {archived_specs} archived)\n",
            "\n",
            "Now:\n",
            "  Total tasks: {total_tasks}\n",
            "  Done: {done}\n",
            "  Verified done: {verified}\n",
            "  Manual done: {manual}\n",
            "  Dead: {dead}\n",
            "  Regressed: {regressed}\n",
            "  Running: {running}\n",
            "  Pending: {pending}\n",
            "  Unmarked: {unmarked}\n",
            "  Completion rate: {rate}%\n",
            "\n",
            "History:\n",
            "{history}",
        ),
        total_specs = counts.total_specs,
        active_specs = counts.active_specs,
        archived_specs = counts.archived_specs,
        total_tasks = counts.total_tasks,
        done = counts.done,
        verified = counts.verified,
        manual = counts.manual,
        dead = counts.dead,
        regressed = counts.regressed,
        running = counts.running,
        pending = counts.pending,
        unmarked = counts.unmarked,
        rate = rate(counts.completion),
        history = history_text::text(history),
    );
    for line in blocks::text(&report.blocks)
        .iter()
        .chain(sizes_text::text(&report.sizes, &report.config.limits).iter())
    {
        text.push('\n');
        text.push_str(line);
    }
    if let Some(validation) = &report.validation {
        text.push_str("\n\n");
        text.push_str(&validation::text(validation).join("\n"));
    }
    text.push_str("\n\n");
    text.push_str(&coverage::text(&report.coverage).join("\n"));
    text
}

/// Writes the `completionRate`, `coverage`, `durations`, `history`, `now`,
/// `planning`, `specs`, `tokens` and `validation` members as JSON.
///
/// Implements: rust-report/report-summary
/// Implements: rust-report/report-history
/// Implements: rust-report/report-history-blocks
/// Implements: rust-report/report-sizes
/// Implements: rust-report/report-validation
/// Implements: rust-report/report-coverage
/// Implements: rust-report/report-usage
pub(crate) fn json(report: &Report) -> Value {
    history_json::document(report)
}

/// Writes hundredths of a percent as JavaScript writes the same number.
fn rate(hundredths: u64) -> String {
    let whole = hundredths / 100;
    let fraction = hundredths % 100;
    if fraction == 0 {
        return whole.to_string();
    }
    if fraction.is_multiple_of(10) {
        return format!("{whole}.{}", fraction / 10);
    }
    format!("{whole}.{fraction:02}")
}
