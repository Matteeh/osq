//! Locating one change and reading the facts both change documents share.
//!
//! Implements: rust-show/change-operation
//! Implements: rust-show/actions-operation

use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_storage::ChangeEntry;

use crate::facts::{self, Facts, LandFacts};
use crate::lookup::Found;
use crate::model::{self, Change};

/// One change located and read, with the facts its document is built from.
pub(crate) struct Source {
    /// The project's config, git state and change listing.
    pub(crate) facts: Facts,
    /// The archived change's git land facts, when git is on and it is archived.
    pub(crate) land: Option<LandFacts>,
    /// The change's model.
    pub(crate) change: Change,
}

/// Reads the change a selector names for the given command.
///
/// # Errors
///
/// Returns [`FeatureError::not_found`] or [`FeatureError::conflict`] when the
/// selector matches no change or several, and [`FeatureError::failed`] for the
/// command when the project or change cannot be read.
///
/// Implements: rust-show/change-operation
/// Implements: rust-show/actions-operation
pub(crate) fn load(root: &Path, selector: &str, command: &str) -> Result<Source, FeatureError> {
    let facts = facts::read(root).map_err(|error| as_failure(command, error))?;
    let found = resolve(&facts, selector)?;
    let land = facts
        .land(&found)
        .map_err(|error| as_failure(command, error))?;
    let mut change = model::read(&found, &facts, land.as_ref())
        .map_err(|message| FeatureError::failed(command, message))?;
    change.runs_after = facts
        .runs_after(&found, change.approved_hash.is_some())
        .map_err(|error| as_failure(command, error))?;
    Ok(Source {
        facts,
        land,
        change,
    })
}

/// Names a feature failure as the command's own.
pub(crate) fn as_failure(command: &str, error: FeatureError) -> FeatureError {
    match error {
        FeatureError::Failed { message, .. } => FeatureError::failed(command, message),
        other => other,
    }
}

/// Resolves a selector as TypeScript's `resolveChangeFolder` does.
fn resolve(facts: &Facts, selector: &str) -> Result<Found, FeatureError> {
    let trimmed = selector.trim();
    if trimmed.is_empty() {
        return Err(FeatureError::not_found("Change selector is empty"));
    }
    let entries = facts.entries();
    let exact: Vec<&ChangeEntry> = entries
        .iter()
        .filter(|entry| entry.folder == trimmed)
        .collect();
    match exact.as_slice() {
        [] => {}
        [entry] => return Ok(found(entry)),
        _ => {
            return Err(FeatureError::conflict(format!(
                "Change selector \"{trimmed}\" matches folders in more than one location"
            )));
        }
    }
    if trimmed.bytes().all(|byte| byte.is_ascii_digit())
        && let Ok(number) = trimmed.parse::<u128>()
    {
        let matches: Vec<&ChangeEntry> = entries
            .iter()
            .filter(|entry| leading_number(&entry.folder) == Some(number))
            .collect();
        match matches.as_slice() {
            [] => {}
            [entry] => return Ok(found(entry)),
            _ => {
                return Err(FeatureError::conflict(format!(
                    "Change id \"{trimmed}\" matches {} preserved folders",
                    matches.len()
                )));
            }
        }
    }
    Err(FeatureError::not_found(format!(
        "Change \"{trimmed}\" was not found"
    )))
}

/// Builds the found-change view of one listing entry.
fn found(entry: &ChangeEntry) -> Found {
    Found {
        folder: entry.folder.clone(),
        path: entry.path.clone(),
        location: entry.location,
    }
}

/// The leading digit run of a folder name, or `None` without digits.
pub(crate) fn leading_number(folder: &str) -> Option<u128> {
    let digits = leading_digits(folder);
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

/// The leading ASCII digit run of a folder name.
pub(crate) fn leading_digits(folder: &str) -> &str {
    let end = folder
        .bytes()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(folder.len());
    &folder[..end]
}
