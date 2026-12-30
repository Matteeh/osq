# Spec Delta: rust-lint

## ADDED Requirements

### Requirement: Lint without Rust
`lint` SHALL check a change of a project that has no root `Cargo.toml` as it
checks any other. Its link gates then see no Rust file, so they find nothing.

#### Scenario: A project with only TypeScript
- **WHEN** `lint` runs with the query `1` in a project that holds an empty `osq.toml`, a `package.json`, an empty `verify.cjs`, and a change `001-a` with the proposal, the task and the delta of the scenario's fixture, which adds the requirement "Greeting" to a new capability `greet`
- **THEN** its output is `001-a: valid` and a newline, and with an empty line in place of the delta's `SHALL` sentence it fails, and every finding names the delta's file
