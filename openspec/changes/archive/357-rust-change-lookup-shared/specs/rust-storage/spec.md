## ADDED Requirements

### Requirement: Change id lookup
The storage kernel SHALL find the changes a change id names in a listing a
feature built, with

- `changes_named<'a, T: AsRef<ChangeEntry>>(listing: &'a [T], id: &ChangeId, locations: &[Location]) -> Vec<&'a T>`,
  which keeps, in the listing's order, every item whose entry's `location`
  is one of `locations` and whose `folder` the id names, as rust-core
  "Change ids" says; and
- `find_change<'a, T: AsRef<ChangeEntry>>(listing: &'a [T], query: &str, slug: bool, locations: &[Location]) -> Result<&'a T, ChangeLookupError>`,
  which reads `query` with rust-core `parse_change_id(query, slug)` and
  gives the first item `changes_named` keeps for that id.

`ChangeLookupError` SHALL be `NotAnId(ChangeIdError)` when core refuses the
query, and `NotFound(ChangeNotFound)`, built with rust-core
`ChangeNotFound::new(query, slug)` from the query as given, when no item is
kept. It SHALL implement `std::error::Error`, and its display SHALL be the
held error's display. `ChangeEntry` SHALL implement `AsRef<ChangeEntry>`, so
a listing of entries, of references to entries, or of a feature's own
records that implement `AsRef<ChangeEntry>` all work. Both functions do no
IO. Every Rust feature that finds the change an id names in a listing of
`ChangeEntry` folders SHALL find it through these two functions, and SHALL
keep no loop of its own that matches ids against folders; how a listing is
built stays with each feature.

#### Scenario: Change found by id
- **WHEN** a test runs `find_change` with the row's query, `slug` and locations over the listing, in this order, of the active `001-alpha`, the active `012-beta`, the archived `003-gamma`, the active `004-delta`, the archived `004-delta` and the rejected `005-eps`
- **THEN** it gives the row's item, or a `ChangeLookupError` displayed as the row's text, where `<forms>` is `give the change's number, such as 7 or 007, or its full folder name` and `<slug forms>` is `give the change's number, such as 7 or 007, its full folder name, or that name without its number`:

| Query | Slug | Locations | Result |
|---|---|---|---|
| `1` | false | active | the active `001-alpha` |
| `012-beta` | false | active | the active `012-beta` |
| `3` | false | active | `no change matches "3"; <forms>` |
| `3` | false | active, archived | the archived `003-gamma` |
| `4` | false | archived | the archived `004-delta` |
| `4` | false | active, archived | the active `004-delta` |
| `gamma` | true | archived | the archived `003-gamma` |
| `gamma` | false | archived | `no change matches "gamma"; <forms>` |
| `x` | true | active, archived, rejected | `no change matches "x"; <slug forms>` |
| `5` | false | active, archived | `no change matches "5"; <forms>` |
| `5` | false | rejected | the rejected `005-eps` |
| `1]` | false | active | `"1]" is not a change id; <forms>` |

#### Scenario: Changes named by an id
- **WHEN** a test runs `changes_named` with the number id `4` and the locations active and archived over the listing of "Change found by id", once as a slice of `ChangeEntry` and once as a slice of references to those entries
- **THEN** both give the active `004-delta` and then the archived `004-delta`, and with the number id `9` both give no item
