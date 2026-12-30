---
title: osq's own plans get a notice when they touch the agents' instructions
depends_on: ["443"]
verify: pnpm verify
features:
  reads: []
---
## Goal

Approving a change of this repository that edits what agents are told says so
in red. The prompts are written in two TypeScript files and, since the switch,
in Rust files that no setting names.

## Verify

`pnpm verify`

It runs the typechecks, the build, every TypeScript test and lint, and with
them the test that keeps `osq.toml` equal to `osq.config.ts`.

Tried on 2026-12-30 on a copy of this repository: both named tests pass, 18 of
18, the typecheck and lint are clean, and the full TypeScript suite passes
except for three tests that need a git repository, which the copy was not. An
osq built from 443 reads the file, and one built before it refuses the key.

## Non-goals

- Other notice settings for this repository.
- The osq code. Change 443 taught Rust osq to read `[notices]`.

## Surface

- Changed: `osq.toml` and `osq.config.ts` of this repository. Nothing a user of osq sees.

## Decisions

- ADR 001: unchanged.
- ADR 004: unchanged.
- ADR 005: unchanged.
- ADR 010: unchanged.
- ADR 012: unchanged.
- ADR 015: unchanged.
- ADR 018: unchanged.
- ADR 019: unchanged.
- ADR 021: unchanged.
- ADR 022: unchanged.
- ADR 023: unchanged.
- ADR 024: unchanged.
- ADR 025: `osq.toml` is written by hand and kept equal to `osq.config.ts` by its test.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: `[notices]` uses a key rust-config reads since 443.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: unchanged.
- ADR 035: unchanged.

## Assumptions

- Every osq that reads this repository's `osq.toml` is built from 443 or later. An older one refuses the key.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-config/spec.md`: "Own repository config" moves `notices.rulePaths` from the note to the table.
- `specs/cli-foundation/spec.md`: "Notices configuration" names the two Rust paths.
