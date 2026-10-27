## ADDED Requirements

### Requirement: Land modes
`osq-core` SHALL hold, with no IO, `LandMode` with the variants `Auto` and
`Manual`, exported from the crate root and deriving `Debug`, `Clone`,
`Copy`, `PartialEq` and `Eq`, as ADR 031 section 5 names them. `as_str`
gives `auto` or `manual`, and `LandMode::parse(text: &str) ->
Option<LandMode>` gives the mode whose `as_str` equals the text and `None`
for any other text, case and whitespace included.

#### Scenario: Land mode text
- **WHEN** `LandMode::parse` reads each text below
- **THEN** it gives the row's result, and `as_str` of each mode it gives is the text

| Text | Result |
|---|---|
| `auto` | `Some(LandMode::Auto)` |
| `manual` | `Some(LandMode::Manual)` |
| `Manual` | `None` |
| ` auto` | `None` |
| empty | `None` |
