# Spec Delta: rust-retry

## MODIFIED Requirements

### Requirement: Retry command
`osq-feature-retry` SHALL expose one public item, `RetryFeature`, a unit
struct that implements core's `Feature` and derives `Clone`, `Copy`,
`Debug` and `Default`. Its `name()` is `retry`, and its `commands()` is one
command with the name `retry`, the summary `clear a dead or regressed task
or change so it runs again` and the usage `<id> <task|change>`, with the
access `Human`. The crate
depends on `osq-core`, `osq-kernel-storage`, `osq-kernel-specs`,
`osq-kernel-config`, `osq-kernel-vcs` and `osq-kernel-harnesses`, and on no
feature crate.

#### Scenario: Retry feature commands
- **WHEN** a test reads `RetryFeature`'s name and commands
- **THEN** the name is `retry`, and the commands are exactly one, with the name `retry`, the summary `clear a dead or regressed task or change so it runs again` the usage `<id> <task|change>` and the access `Human`
