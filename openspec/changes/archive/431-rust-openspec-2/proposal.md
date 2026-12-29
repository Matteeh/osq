---
title: Rust specs follow OpenSpec 2.x
depends_on: []
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [spec-lint-and-approve]
---
## Goal

osq's Rust code is checked against OpenSpec 1.13.1, from September 2026.
OpenSpec is at 2.4.2, and the weekly check against the newest version has
failed since 2026-11-23. This change follows 2.x where it makes osq better,
says where osq differs on purpose, and makes that check pass again:

- A living spec that Rust osq creates has a blank line after `## Purpose`.
- Text in a delta spec that archiving would lose is refused.
- OpenSpec's limit of 500 characters per requirement is not followed.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, OpenSpec parity and the mutation check on the changed lines.
`pnpm verify` runs once as the change's `check`.

All three tasks were built in a throwaway clone on 2026-12-29. Both passed there: the
script with 20 mutants and none missed, and `pnpm verify`. Every living spec and every
archived change gave the same answer in Rust and in OpenSpec 2.4.2.

## Non-goals

- Splitting long requirements.
- OpenSpec's skills, presets, stores and lifecycle actions.
- TypeScript osq. It keeps OpenSpec 1.13.1, its merge and its validator, and its own weekly workflow, `openspec-latest.yml`, stays red until it is deleted.
- A `## Purpose` in the delta of a capability that exists. Archiving ignores it, and OpenSpec does not warn about it either.

## Surface

- Added: `text-outside-requirement` (lint finding of Rust osq)

## Decisions

- ADR 022: the rules stay in the specs kernel.
- ADR 023: the new finding gets its own small file.
- ADR 024: each new test names its `Covers:`.
- ADR 025: living specs that exist keep their bytes; only new ones get the blank line.
- ADR 026: amended by task 3 with what osq follows of 2.x and what not. The pinned OpenSpec moves to the dev-only folder this ADR asks for.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: no command is added.
- ADR 029: no config key is added.
- ADR 030: unchanged. No event is added.
- ADR 031: unchanged. No lock is taken.
- ADR 032: everything stays synchronous.
- ADR 033: unchanged. A headless planner sees the new finding as any other.
- ADR 034: no operation is added.
- ADR 035: no state is touched.

## Assumptions

- ADR 026 is amended in place, not by a new ADR. Approving this change approves the text in `adr-026-amendment.md`.
- The queue item waited for the switch. That is not needed: the replay check reads a spec with and without the blank line as the same, so it holds whichever osq archives.
- No existing plan trips the new rule. On 2026-12-29 none of this repository's 1,071 delta specs, archived ones included, held such text.
- Task 1 needs the network once, for `pnpm install`.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

- Run `pnpm install` in the main checkout, so the parity check finds OpenSpec 2.4.2.
- A change that was already running and edits the specs kernel needs `pnpm install` in its worktree after it syncs with this one. Its verify says so.

## Delta

- `specs/rust-specs/spec.md`: MODIFIED Validation findings, Delta spec validation, Delta merge, Change merge, Archive parity cases, Archive replay and OpenSpec validate parity.
- `specs/rust-core/spec.md`: ADDED OpenSpec parity pin; MODIFIED Code ownership and Verify script parity step.
- `specs/rust-archive/spec.md`: MODIFIED Archive parity.
