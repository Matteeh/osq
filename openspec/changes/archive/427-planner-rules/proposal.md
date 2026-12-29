---
title: The planner's guide covers three mistakes past plans made
depends_on: []
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [rust-core, rust-init, rust-doctor]
---
## Goal

`PLANNER.md` gets three rules clearer or for the first time. The one on sharing a
file held the default, the way to share and what halts a change in a single long
bullet. Nothing said that a plan around an outside program needs that program's real
output, though a guessed format passes its own test. And nothing said what to do when
an unlanded change already modifies the same requirement, where the one that archives
last replaces the other's text. This is the part of the `rust-switch` item that
changes a text osq installs in every project.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust checks, which compare the block that Rust `init` writes and
`doctor` checks. `pnpm verify` runs at archive for the TypeScript side.

The change was built in a throwaway clone on 2026-12-28 with the script in this
folder. The init, doctor and core tests of the Rust crates passed, and so did
`pnpm verify`.

## Non-goals

- Any other rule of the block, and any new lint finding.
- `AGENTS.md`, which 426 changes.

## Surface

- Changed: the managed block of `PLANNER.md` (document section)

## Decisions

- ADR 001: unchanged; no loader is involved.
- ADR 004: unchanged; no OpenSpec call is involved.
- ADR 005: unchanged.
- ADR 010: unchanged.
- ADR 012: unchanged.
- ADR 015: unchanged.
- ADR 018: a steering planner reads the same new rules.
- ADR 019: a tapped planner does too.
- ADR 021: autopilot's planner does too.

## Assumptions

- A project that upgrades osq runs `osq init` once to get the new text, and `osq doctor` says so until then, as with every earlier change to the block.

## Contract

The delta below holds the contract.

## Human steps

None

## Delta

- `specs/cli-foundation/spec.md`: MODIFIED Planner protocol rules in documentation and templates.
