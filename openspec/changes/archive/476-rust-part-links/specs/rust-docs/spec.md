# rust-docs

## MODIFIED Requirements

### Requirement: Docs operation
`osq-feature-docs` SHALL expose one public item, the unit struct
`DocsFeature`, which implements rust-core's `Feature`. Its name SHALL be
`docs`, it SHALL have no commands, and its operations SHALL be `docs`, with the
summary `Every capability and decision: rules, code, tests and recent changes`
and the path `docs`, and then `links` of "Links operation", with the summary
`Which parts of the software use which other parts` and the path `links`. Both
have the access `Read` and no inputs. `call` SHALL answer `docs` with the
"Docs document" of the call's root as JSON, and an operation that is neither with
`FeatureError::unknown_operation`. `run` SHALL return
`FeatureError::unknown_command`.

#### Scenario: Docs operation offered
- **WHEN** a test reads `DocsFeature`'s name, commands and operations, calls the operation `system` and runs the command `docs`
- **THEN** they are as above, and the errors are `unknown_operation("system")` and `unknown_command("docs")`

## ADDED Requirements

### Requirement: Links operation
The operation `links` SHALL answer with `{"parts": [...]}`: every capability that
owns the `Cargo.toml` of a member of the root's Cargo workspace, by name. Each
part has its `name` and `uses`, the names of the other capabilities whose
members its own members use, as rust-linter "Member uses" gives them, each once
and by name. A member that no capability owns gives no part and is in no `uses`.
A root without a `Cargo.toml` SHALL give no parts, because osq reads uses from
Rust workspaces only. A workspace that cannot be read SHALL give
`FeatureError::failed` for `links`.

#### Scenario: Parts that use each other
- **GIVEN** the crate `shop` of `selling`, the crates `price/a` and `price/b` of `pricing`, the crate `mail` of `letters`, the crate `lost` of nobody, and `website`, which owns no crate
- **WHEN** `shop` uses `lost`, both price crates and a crate from outside, `price/a` uses `price/b`, and `price/b` and `lost` use `mail`
- **THEN** the parts are `letters`, which uses nothing, `pricing`, which uses `letters`, and `selling`, which uses `pricing`

#### Scenario: Links of other projects
- **WHEN** `links` is called on a project without a `Cargo.toml`, and again when it has one without a workspace
- **THEN** the first gives no parts, and the second fails with a text that starts with `links failed: `
