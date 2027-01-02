---
title: A change that waited starts right away
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

When the change it waited for has archived, a waiting change starts at once.
Today it can lie still for up to 30 seconds first.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was tried in a copy of the repository on 2026-12-31: clippy is clean
for the crate and its tests pass. Three small changes in a row took 4 seconds
instead of 68.

## Non-goals

- Other lanes, whose ends already change watched files.
- The length of the poll.

## Surface

None

## Decisions

- ADR 003: no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands use the same code.
- ADR 016: each edit stays in the folder of the capability that owns it.
- ADR 017: no language is touched.
- ADR 022: no crate gains a dependency.
- ADR 023: no public item changes.
- ADR 024: each new test and function carries its link line.
- ADR 025: no file changes its place or format.
- ADR 026: no parser changes.
- ADR 027: scheduling is not touched.
- ADR 028: no command is added.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the steps and their order stay; the sleep between two passes ends sooner.
- ADR 032: the lane signals through the wake source that exists.
- ADR 033: autopilot is not touched.
- ADR 034: no state name is added outside storage.
- ADR 035: no record changes.

## Assumptions

- A cut that succeeds moves the stacked copy away, so the next pass does not start it again.

## Contract

The exact text is in the delta specs.

## Human steps

None

## Delta

- `rust-loop`: "Cut starts" says when the end of a cut wakes the loop.

No two tasks share a file.
