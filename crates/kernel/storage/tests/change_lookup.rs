//! Proves the storage kernel finds the changes a change id names in a
//! listing built in memory, reading and writing no file.

use std::path::PathBuf;

use osq_core::{ChangeId, parse_change_id};
use osq_kernel_storage::{ChangeEntry, ChangeLookupError, Location, changes_named, find_change};

/// The made-up project root every entry's path sits under.
const ROOT: &str = "/made-up/root";

/// The row's expected outcome.
enum Expected {
    /// The row finds this folder at this location.
    Item(&'static str, Location),
    /// The row is refused with this text.
    Error(String),
}

/// One row of "Change found by id": query, slug, locations and outcome.
type Row = (&'static str, bool, &'static [Location], Expected);

/// Builds one change entry under the made-up root.
fn entry(folder: &str, location: Location) -> ChangeEntry {
    let mut path = PathBuf::from(ROOT).join("openspec/changes");
    match location {
        Location::Active => {}
        Location::Archived => path.push("archive"),
        Location::Rejected => path.push("rejected"),
    }
    path.push(folder);
    ChangeEntry {
        folder: folder.to_owned(),
        location,
        path,
    }
}

/// The listing of "Change found by id", in its order.
fn listing() -> Vec<ChangeEntry> {
    vec![
        entry("001-alpha", Location::Active),
        entry("012-beta", Location::Active),
        entry("003-gamma", Location::Archived),
        entry("004-delta", Location::Active),
        entry("004-delta", Location::Archived),
        entry("005-eps", Location::Rejected),
    ]
}

/// The rows of "Change found by id" that find an item.
fn item_rows() -> Vec<Row> {
    let active = &[Location::Active][..];
    let archived = &[Location::Archived][..];
    let active_archived = &[Location::Active, Location::Archived][..];
    let rejected = &[Location::Rejected][..];
    vec![
        (
            "1",
            false,
            active,
            Expected::Item("001-alpha", Location::Active),
        ),
        (
            "012-beta",
            false,
            active,
            Expected::Item("012-beta", Location::Active),
        ),
        (
            "3",
            false,
            active_archived,
            Expected::Item("003-gamma", Location::Archived),
        ),
        (
            "4",
            false,
            archived,
            Expected::Item("004-delta", Location::Archived),
        ),
        (
            "4",
            false,
            active_archived,
            Expected::Item("004-delta", Location::Active),
        ),
        (
            "gamma",
            true,
            archived,
            Expected::Item("003-gamma", Location::Archived),
        ),
        (
            "5",
            false,
            rejected,
            Expected::Item("005-eps", Location::Rejected),
        ),
    ]
}

/// The rows of "Change found by id" that are refused.
fn refused_rows() -> Vec<Row> {
    let forms = "give the change's number, such as 7 or 007, or its full folder name";
    let slug_forms = "give the change's number, such as 7 or 007, its full folder name, or that name without its number";
    let active = &[Location::Active][..];
    let archived = &[Location::Archived][..];
    let active_archived = &[Location::Active, Location::Archived][..];
    let all = &[Location::Active, Location::Archived, Location::Rejected][..];
    vec![
        (
            "3",
            false,
            active,
            Expected::Error(format!("no change matches \"3\"; {forms}")),
        ),
        (
            "gamma",
            false,
            archived,
            Expected::Error(format!("no change matches \"gamma\"; {forms}")),
        ),
        (
            "x",
            true,
            all,
            Expected::Error(format!("no change matches \"x\"; {slug_forms}")),
        ),
        (
            "5",
            false,
            active_archived,
            Expected::Error(format!("no change matches \"5\"; {forms}")),
        ),
        (
            "1]",
            false,
            active,
            Expected::Error(format!("\"1]\" is not a change id; {forms}")),
        ),
    ]
}

/// Checks one row of "Change found by id" against the listing.
fn check(listing: &[ChangeEntry], row: Row) {
    let (query, slug, locations, expected) = row;
    match expected {
        Expected::Item(folder, location) => {
            let found = find_change(listing, query, slug, locations)
                .unwrap_or_else(|error| panic!("{query:?} with {locations:?}: {error}"));
            assert_eq!(
                (found.folder.as_str(), found.location),
                (folder, location),
                "{query:?} as slug {slug} with {locations:?} found the wrong item"
            );
        }
        Expected::Error(text) => {
            let error: ChangeLookupError = find_change(listing, query, slug, locations).expect_err(
                &format!("{query:?} as slug {slug} with {locations:?} found an item"),
            );
            let _: &dyn std::error::Error = &error;
            assert_eq!(
                error.to_string(),
                text,
                "{query:?} as slug {slug} with {locations:?} displayed the wrong text"
            );
        }
    }
}

/// Proves "Change found by id", one row at a time.
///
/// Covers: rust-storage/change-found-by-id
#[test]
fn change_found_by_id() {
    let listing = listing();
    for row in item_rows().into_iter().chain(refused_rows()) {
        check(&listing, row);
    }
}

/// Proves "Changes named by an id" over entries and over references to them.
///
/// Covers: rust-storage/changes-named-by-an-id
#[test]
fn changes_named_by_an_id() {
    let listing = listing();
    let refs: Vec<&ChangeEntry> = listing.iter().collect();
    let locations = [Location::Active, Location::Archived];
    let named = |id: &ChangeId| {
        let direct: Vec<(String, Location)> = changes_named(&listing, id, &locations)
            .into_iter()
            .map(|entry| (entry.folder.clone(), entry.location))
            .collect();
        let through_refs: Vec<(String, Location)> = changes_named(&refs, id, &locations)
            .into_iter()
            .map(|entry| (entry.folder.clone(), entry.location))
            .collect();
        assert_eq!(direct, through_refs, "references named other changes");
        direct
    };
    let expected = [
        (String::from("004-delta"), Location::Active),
        (String::from("004-delta"), Location::Archived),
    ];
    let four = parse_change_id("4", false).expect("4 is a change id");
    let nine = parse_change_id("9", false).expect("9 is a change id");
    assert_eq!(named(&four), expected);
    assert!(named(&nine).is_empty(), "9 named a change");
}
