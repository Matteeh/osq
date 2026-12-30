---
title: Rust osq knows its version, answers help, and doctor's texts are right
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

Rust osq is version 0.4.0 instead of 0.0.0, so its commits say which osq wrote
them. `osq --version` and `osq help` answer instead of being refused. Doctor's
line in the help names no single harness, and its price warning leaves out
`<synthetic>`, which is no model.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code change was tried on a throwaway copy on 2026-12-29: the commands gave
the texts below, and no existing test but doctor's own command test had to change.

## Non-goals

- A release or a tag, which the human makes.
- The version in `package.json`, which is TypeScript osq's.
- `osq help <command>`: words after `help` are ignored, as they are after `--help`.
- Changing the versions old commits and events hold.
- Prices for real models, which the human sets in `osq.toml`.

## Surface

- Added: `osq --version` and `osq -V`, which print the version, as TypeScript osq does.
- Added: `osq help`, the same as `osq --help`.
- Changed: `Osq-Version` in commits, `osq_version` in `started` events and the version in `osq status` are 0.4.0 instead of 0.0.0.
- Changed: doctor's summary in `osq --help`, and its `planning-prices` line, which never names `<synthetic>`.

## Decisions

- ADR 022: the version and help stay in the CLI app, which holds no feature logic.
- ADR 023: two small pure functions read the first argument.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: no format changes; the version field gets another value.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged.
- ADR 028: help texts still come from each feature's `Command` data.
- ADR 029: unchanged.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: unchanged.
- ADR 035: unchanged.

## Assumptions

- 0.4.0 is the version the human chose on 2026-12-29.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-cli/spec.md`: MODIFIED Command line result, CLI reference JSON.
- `specs/rust-doctor/spec.md`: MODIFIED Doctor command, Doctor planning prices.
