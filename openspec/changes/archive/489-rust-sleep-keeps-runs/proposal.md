---
title: A computer that sleeps no longer kills a running task
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

A task that the watcher itself is running goes on after the computer slept.
Today osq compares its start time with the clock on waking, finds it older than
45 minutes, and kills a healthy run.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was built and tried on 2027-01-02: all tests of the crate pass, and
of 12 mutants none is missed.

## Non-goals

- A task started by hand with `osq run` while a watcher looks on.
- The time limits of a run.

## Surface

None

## Decisions

- ADR 003: no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands use the same code.
- ADR 016: the edit stays in the loop kernel.
- ADR 017: no language is touched.
- ADR 022: no crate gains a dependency.
- ADR 023: no public item changes its type.
- ADR 024: no link rule changes.
- ADR 025: no file changes its place or format.
- ADR 026: parsing a record's text stays where it is.
- ADR 027: scheduling is not touched.
- ADR 028: no command or operation changes.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the steps and their order stay.
- ADR 032: section 5 says what the loop may reap at most, and it now reaps less.
- ADR 033: autopilot keeps its rules.
- ADR 034: no state name is added outside storage.
- ADR 035: no record changes.

## Assumptions

- A lane always ends: its agent, its verify commands and its git calls each have a time limit, kept with a clock that stands still during sleep.
- The loop can only vouch for its own lanes, so every other lock is reaped as today.

## Contract

The exact text is in the delta spec.

## Human steps

None

## Delta

- `rust-loop`: "Lock reaping" never reaps the lock of a live lane, and gives no deadline for it.
