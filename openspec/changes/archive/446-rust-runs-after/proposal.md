---
title: The change page says which changes an approval waits for
depends_on: ["443"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

A change can be approved while others are still running, and osq then runs it
after them. The person approving sees that only afterwards. After this change
`osq show` and the change's page name those changes and the reason before the
approval, by the same rules `osq approve` uses.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on a throwaway copy of this repository on 2026-12-30, on top
of 442 and a trial of 443. All 1,888 tests that are no corpus tests passed. The
mutation check missed two mutants, and two more rows of "What a draft waits for"
now catch them. For change 443 `osq show` gave the same line as TypeScript's.

## Non-goals

- New reasons to wait. What `osq approve` does and prints stays the same.
- The dashboard's code. It already shows `runsAfter` when the document has it.

## Surface

- Added: `osq show` prints `Runs after:` below `Depends on:`.
- Added: `runsAfter` in `osq show --json` and in the change document.

## Decisions

- ADR 022: approve and show may not use each other, so the rules move to the vcs kernel, which already reads a dependency's state.
- ADR 023: the vcs kernel gains a dependency on the specs kernel, which is in its own layer.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: `.run/stacked-on` keeps its format.
- ADR 026: the proposals are read by the specs kernel's parser.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: no new key.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: the document stays one operation of the show feature.
- ADR 035: unchanged; every answer still comes from git and the files.

## Assumptions

- A git read that fails makes `osq show` fail, as its other git reads do.
- Changes in the default branch's archive are skipped with one listing instead of one git call each, so `osq show` stays fast on a long history.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-vcs/spec.md`: adds "Awaited changes" and "Awaited for approval", which hold the rules "Stacked approval" had.
- `specs/rust-approve/spec.md`: "Stacked approval" points to them. Its scenarios do not change.
- `specs/rust-show/spec.md`: adds "Show runs after"; "Show text", "Show JSON" and "Change document" name it.
