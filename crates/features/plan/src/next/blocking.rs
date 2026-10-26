//! Walking the queue to find the items one item needs.

use std::collections::BTreeSet;

use crate::queue::QueueRow;

use super::failure::Failure;

/// The failures that block any of the given items, in failure order.
pub(super) fn blockers<'a>(
    failures: &'a [Failure],
    rows: &[QueueRow],
    slugs: &[&str],
) -> Vec<&'a Failure> {
    failures
        .iter()
        .filter(|failure| slugs.iter().any(|slug| blocks(failure, rows, slug)))
        .collect()
}

/// Whether one failure's slug is among the slugs an item needs.
fn blocks(failure: &Failure, rows: &[QueueRow], slug: &str) -> bool {
    needed(rows, slug).contains(&failure.slug)
}

/// The slugs an item needs: its unmet slugs and theirs, until none is new.
fn needed(rows: &[QueueRow], slug: &str) -> BTreeSet<String> {
    let mut needed = BTreeSet::new();
    let Some(item) = row(rows, slug) else {
        return needed;
    };
    let mut pending = item.unmet.clone();
    while let Some(current) = pending.pop() {
        if !needed.insert(current.clone()) {
            continue;
        }
        if let Some(next) = row(rows, &current) {
            pending.extend(next.unmet.iter().cloned());
        }
    }
    needed
}

/// Finds one queue row by slug.
fn row<'a>(rows: &'a [QueueRow], slug: &str) -> Option<&'a QueueRow> {
    rows.iter().find(|row| row.slug == slug)
}
