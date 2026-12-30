# Spec Delta: rust-approve

## MODIFIED Requirements

### Requirement: Approve feature
`osq-feature-approve` SHALL expose one public item, the unit struct
`ApproveFeature`, which implements rust-core's `Feature`, holds no storage
connection (ADR 028), and derives `Clone`, `Copy`, `Debug` and `Default`.
Its `name` SHALL be `approve`, and its `commands` SHALL be `approve` and then
`reject`, with the summaries and usages "Approve feature commands" gives and the access
`Human`, so only a person can run them through a server.

#### Scenario: Approve feature commands
- **WHEN** a test reads `ApproveFeature`'s name and commands
- **THEN** the name is `approve`, and the commands are, in order, one with the name `approve`, the summary `lint, hash, and approve change folders` and the usage `<id> [--base-ok] [--ignore-dirty]`, and one with the name `reject`, the summary `move an eligible active change intact into rejected history` and the usage `<id> --reason <text>`, both with the access `Human`
