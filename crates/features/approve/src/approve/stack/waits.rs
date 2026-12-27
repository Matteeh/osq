//! Deciding whether a folder already waits for the change being approved.

use std::fs;
use std::path::Path;

use osq_core::{FeatureError, parse_change_id};
use osq_kernel_specs::read_proposal;
use osq_kernel_storage::{Location, changes_named};

use super::select::{Context, closure};

/// Whether `folder` already waits for `change`, through an entry at its own
/// path or at the path of a folder in its closure.
///
/// # Errors
///
/// Returns a `Failed` error with the command `approve` when a git read in the
/// closure fails.
///
/// Implements: rust-approve/stacked-approval
pub(super) fn waits_for(
    context: &Context<'_>,
    folder: &str,
    change: &str,
) -> Result<bool, FeatureError> {
    let Some(path) = context.paths.get(folder) else {
        return Ok(false);
    };
    if names_change(context, path, change) {
        return Ok(true);
    }
    for reached in closure(context, folder)? {
        if let Some(path) = context.paths.get(&reached)
            && names_change(context, path, change)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether an entry at `path` names `change`, whatever state `change` reads.
///
/// Implements: rust-approve/stacked-approval
fn names_change(context: &Context<'_>, path: &Path, change: &str) -> bool {
    let proposal = read_proposal(&path.join("proposal.md")).ok();
    for id in proposal
        .map(|proposal| proposal.depends_on)
        .unwrap_or_default()
    {
        if let Some(folder) = named_folder(context, &id)
            && folder == change
        {
            return true;
        }
    }
    let text = fs::read_to_string(path.join(".run/stacked-on")).unwrap_or_default();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 4 || fields[2] != "overlap" {
            continue;
        }
        if fields[0] == change {
            return true;
        }
    }
    false
}

/// The first change folder the `depends_on` entry names, as approve lookup
/// matches a query.
///
/// Implements: rust-approve/stacked-approval
fn named_folder(context: &Context<'_>, id: &str) -> Option<String> {
    let id = parse_change_id(id, false).ok()?;
    changes_named(
        context.entries,
        &id,
        &[Location::Active, Location::Archived, Location::Rejected],
    )
    .into_iter()
    .next()
    .map(|entry| entry.folder.clone())
}
