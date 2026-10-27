## ADDED Requirements

### Requirement: Change not found
Core SHALL refuse a change id that names no change with `ChangeNotFound`,
built by `ChangeNotFound::new(input: &str, slug: bool)` from the input as
given and whether a slug was accepted, with no IO. It SHALL implement
`std::error::Error`, and display as `no change matches "<input>"; <forms>`,
`<forms>` being the accepted forms `ChangeIdError` names for the same
`slug` in "Change ids", written once in core.

#### Scenario: Change not found text
- **WHEN** a test builds `ChangeNotFound::new` with the row's input and `slug`
- **THEN** its display is the row's text, where `<forms>` is `give the change's number, such as 7 or 007, or its full folder name` and `<slug forms>` is `give the change's number, such as 7 or 007, its full folder name, or that name without its number`:

| Input | Slug | Display |
|---|---|---|
| `9` | false | `no change matches "9"; <forms>` |
| `  7  ` | false | `no change matches "  7  "; <forms>` |
| `001-alpha-x` | false | `no change matches "001-alpha-x"; <forms>` |
| `alpha` | true | `no change matches "alpha"; <slug forms>` |
