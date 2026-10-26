//! Choosing the next queue item and ordering the active failures.

use std::collections::BTreeMap;

use crate::queue::{Groups, QueueItem, QueueRow, QueueState, change_id};

use super::blocking;
use super::failure::{self, Failure};

/// The refusal header for failures that block the chosen item.
const ACTIVE_FAILURES: &str = "Queue planning is blocked by active failures:";

/// Chooses the named or first eligible item, refusing when none is or a
/// rejection needs `--replan`.
///
/// Implements: rust-plan/next-queue-item
pub(super) fn choose<'a>(
    state: &'a QueueState,
    slug: Option<&str>,
    replan: bool,
    failures: &[Failure],
) -> Result<(&'a QueueItem, &'a QueueRow), String> {
    let index = match slug {
        Some(slug) => named(state, slug, failures)?,
        None => first(state, failures)?,
    };
    let row = &state.rows[index];
    if row.state == "rejected" && !replan {
        return Err(format!(
            "Queue item \"{}\" has {} rejected attempt(s) and no active plan. Re-run with --replan to create a new attempt.",
            row.slug, row.rejections
        ));
    }
    Ok((&state.items[index], row))
}

/// Finds the named item's index, refusing its three named refusals in order.
///
/// Implements: rust-plan/named-next-item
fn named(state: &QueueState, slug: &str, failures: &[Failure]) -> Result<usize, String> {
    let Some(index) = state.rows.iter().position(|row| row.slug == slug) else {
        return Err(format!("Queue item \"{slug}\" is not in the queue."));
    };
    let row = &state.rows[index];
    if row.state != "unplanned" && row.state != "rejected" {
        return Err(format!(
            "Queue item \"{slug}\" already has change {} ({}).",
            row.change.as_deref().unwrap_or(""),
            row.state
        ));
    }
    if row.unmet.is_empty() {
        return Ok(index);
    }
    let blockers = blocking::blockers(failures, &state.rows, &[slug]);
    if !blockers.is_empty() {
        return Err(failure::message(ACTIVE_FAILURES, &blockers));
    }
    Err(format!(
        "Queue item \"{slug}\" is waiting on {}.",
        row.unmet.join(", ")
    ))
}

/// Finds the first eligible item, refusing for blockers or with the summary.
///
/// Implements: rust-plan/next-queue-item
fn first(state: &QueueState, failures: &[Failure]) -> Result<usize, String> {
    if let Some(index) = state
        .rows
        .iter()
        .position(|row| matches!(row.state, "unplanned" | "rejected") && row.unmet.is_empty())
    {
        return Ok(index);
    }
    let candidates = state
        .rows
        .iter()
        .filter(|row| matches!(row.state, "unplanned" | "rejected"))
        .map(|row| row.slug.as_str())
        .collect::<Vec<_>>();
    let blockers = blocking::blockers(failures, &state.rows, &candidates);
    if !blockers.is_empty() {
        return Err(failure::message(ACTIVE_FAILURES, &blockers));
    }
    Err(format!(
        "No queue item is eligible to plan.\n{}",
        summary(&state.rows)
    ))
}

/// Formats one line per queue row for the no-eligible-item refusal.
///
/// Implements: rust-plan/next-queue-item
fn summary(rows: &[QueueRow]) -> String {
    rows.iter()
        .map(|row| {
            let waiting = if row.unmet.is_empty() {
                String::new()
            } else {
                format!(" (waiting on {})", row.unmet.join(", "))
            };
            format!("  - {}: {}{waiting}", row.slug, row.state)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Reads the archived change ids of the given slugs, in their order.
///
/// Implements: rust-plan/next-queue-item
/// Implements: rust-plan/change-folder-files
pub(super) fn landed_ids(slugs: &[String], groups: &BTreeMap<String, Groups>) -> Vec<String> {
    let mut ids = Vec::new();
    for slug in slugs {
        let Some(group) = groups.get(slug) else {
            continue;
        };
        if group.archived.len() == 1 {
            ids.push(change_id(&group.archived[0].entry.folder));
        }
    }
    ids
}
