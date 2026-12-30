## MODIFIED Requirements

### Requirement: Land settings
`parse_config` SHALL read the `[land]` table. Its key `default` is the land
mode a change takes when its proposal names none: the string `auto` or
`manual`, read as rust-core's `LandMode`, `LandMode::Auto` when absent. Its
key `manualFor` lists the paths a person lands every change of, as scope
patterns, none when absent. `Config.land` SHALL be a `LandConfig` with the
fields `default` and `manual_for`, a `Vec<String>`, exported from the crate
root and deriving `Debug`, `Clone`, `PartialEq` and `Eq`. Another string for
`default` SHALL be `InvalidValue` with the key `land.default` and the reason
`must be "auto" or "manual"`. A `manualFor` that is not an array of strings
that are not blank SHALL be `InvalidValue` with the key `land.manualFor` and
the reason `must be a list of scope patterns, each not blank`. The table's
other errors are those every table gives.

#### Scenario: Land default
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table

| Text | Result |
|---|---|
| empty | `land.default` is `LandMode::Auto` |
| `[land]\ndefault = "manual"` | `land.default` is `LandMode::Manual` |
| `[land]\ndefault = "later"` | `InvalidValue { key: "land.default", reason: "must be \"auto\" or \"manual\"" }` |
| `[land]\ndefault = 1` | `WrongType { key: "land.default", expected: "a string" }` |
| `[land]\nmode = "auto"` | `UnknownKey { key: "land.mode" }` |

#### Scenario: Paths a person lands
- **WHEN** `parse_config` reads `[land]` with each `manualFor` below
- **THEN** it returns the result in the table, and `land.default` stays `LandMode::Auto` when the text is valid

| `manualFor` | Result |
|---|---|
| `["packages/**", "docs/"]` | `land.manual_for` is `packages/**`, `docs/` |
| `"packages/**"` | `InvalidValue` for `land.manualFor` |
| `[1]` | `InvalidValue` for `land.manualFor` |
| `["packages/**", " "]` | `InvalidValue` for `land.manualFor` |
