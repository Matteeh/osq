# rust-linter

## ADDED Requirements

### Requirement: Part uses
`part_uses(root: &Path) -> Result<BTreeMap<String, BTreeSet<String>>, ScanError>`
in `osq-kernel-linter` SHALL give every capability that owns the `Cargo.toml` of
a member of the workspace at `root`, with the names of the other capabilities
whose members its own members use, as "Member uses" gives them. A member that no
capability owns gives no part and is in no uses. A root without a `Cargo.toml`
SHALL give none, because uses are read from Rust workspaces only.

#### Scenario: Parts and what they use
- **GIVEN** the crate `shop` of `selling`, the crates `price/a` and `price/b` of `pricing`, the crate `lost` of nobody, and `web`, which owns no crate
- **WHEN** `part_uses` reads the folder before it has a `Cargo.toml`, before it has a `Cargo.lock`, and when `shop` uses all the others, `price/a` uses `price/b` and `lost` uses `shop`
- **THEN** the first gives no parts, the second a `ScanError` that names `Cargo.lock`, and the third `pricing`, which uses nothing, and `selling`, which uses `pricing`
