//! Finding the changes a change id names in a listing a feature built.
//!
//! Both functions are pure and do no IO (ADR 023); how a listing is built
//! stays with each feature.
//!
//! Implements: rust-storage/change-id-lookup

use std::fmt;

use osq_core::{ChangeId, ChangeIdError, ChangeNotFound, parse_change_id};

use super::listing::{ChangeEntry, Location};

/// Lets a listing hold entries, references or a feature's own records.
impl AsRef<ChangeEntry> for ChangeEntry {
    /// Gives the entry itself.
    ///
    /// Implements: rust-storage/change-id-lookup
    fn as_ref(&self) -> &Self {
        self
    }
}

/// Why a change lookup found nothing.
///
/// Implements: rust-storage/change-id-lookup
#[derive(Debug)]
pub enum ChangeLookupError {
    /// Core refused the query as not a change id.
    NotAnId(ChangeIdError),
    /// No change in the listing is named by a well-formed query.
    NotFound(ChangeNotFound),
}

impl fmt::Display for ChangeLookupError {
    /// Writes the held error's display.
    ///
    /// Implements: rust-storage/change-id-lookup
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnId(source) => write!(formatter, "{source}"),
            Self::NotFound(source) => write!(formatter, "{source}"),
        }
    }
}

impl std::error::Error for ChangeLookupError {}

/// Keeps, in the listing's order, every item of `locations` the id names.
///
/// Implements: rust-storage/change-id-lookup
#[must_use]
pub fn changes_named<'a, T: AsRef<ChangeEntry>>(
    listing: &'a [T],
    id: &ChangeId,
    locations: &[Location],
) -> Vec<&'a T> {
    listing
        .iter()
        .filter(|item| {
            let entry = item.as_ref();
            locations.contains(&entry.location) && id.names(&entry.folder)
        })
        .collect()
}

/// Gives the first item `changes_named` keeps for `query`.
///
/// # Errors
///
/// Returns [`ChangeLookupError::NotAnId`] when core refuses `query`, and
/// [`ChangeLookupError::NotFound`] when no item is kept.
///
/// Implements: rust-storage/change-id-lookup
pub fn find_change<'a, T: AsRef<ChangeEntry>>(
    listing: &'a [T],
    query: &str,
    slug: bool,
    locations: &[Location],
) -> Result<&'a T, ChangeLookupError> {
    let id = parse_change_id(query, slug).map_err(ChangeLookupError::NotAnId)?;
    changes_named(listing, &id, locations)
        .into_iter()
        .next()
        .ok_or_else(|| ChangeLookupError::NotFound(ChangeNotFound::new(query, slug)))
}
