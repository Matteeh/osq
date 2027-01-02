# rust-docs

## MODIFIED Requirements

### Requirement: Links operation
The operation `links` SHALL answer with `{"parts": [...]}`: the parts of
rust-linter "Part uses" by name, each with its `name` and `uses`, by name. A
workspace that cannot be read SHALL give
`FeatureError::failed` for `links`.

#### Scenario: Parts that use each other
- **GIVEN** the crate `shop` of `selling`, the crates `price/a` and `price/b` of `pricing`, the crate `mail` of `letters`, the crate `lost` of nobody, and `website`, which owns no crate
- **WHEN** `shop` uses `lost`, both price crates and a crate from outside, `price/a` uses `price/b`, and `price/b` and `lost` use `mail`
- **THEN** the parts are `letters`, which uses nothing, `pricing`, which uses `letters`, and `selling`, which uses `pricing`

#### Scenario: Links of other projects
- **WHEN** `links` is called on a project without a `Cargo.toml`, and again when it has one without a workspace
- **THEN** the first gives no parts, and the second fails with a text that starts with `links failed: `
