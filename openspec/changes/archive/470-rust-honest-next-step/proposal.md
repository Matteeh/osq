---
title: osq says what a change really waits for
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

`osq show` and `osq status` name the change a waiting change waits for. When an
approved change has a task to do and none runs, they say that too, so a stuck
change is seen.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

Both parts were tried in a copy of the repository on 2026-12-31: clippy is clean
for the crate, all its tests pass, and `status` names 466 for the change 469.

## Non-goals

- A new state word in the JSON documents.
- Halts that only the event log knows.
- What `osq` alone, the inbox, prints.

## Surface

The `Next:` line, `next` of `show --json` and the dashboard's next step gain a
detail: `no task runs right now`. The states and commands stay as they are.

## Decisions

- ADR 003: no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the local commands and the server read the same step.
- ADR 016: each edit stays in the folder of the capability that owns it.
- ADR 017: no language is touched.
- ADR 022: no crate gains a dependency.
- ADR 023: no public item changes.
- ADR 024: each new test and function carries its link line.
- ADR 025: no file changes its place or format.
- ADR 026: the text differs from TypeScript's on purpose where that was wrong.
- ADR 027: scheduling is not touched.
- ADR 028: no command is added; the documents keep their members.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the order of the loop is not touched.
- ADR 032: no async code is added.
- ADR 033: autopilot is not touched.
- ADR 034: the crate asks the vcs kernel for what a change waits for, and names no state file.
- ADR 035: no record changes.

## Assumptions

- The dashboard shows a next step's detail as text, as it does for a pause today.

## Contract

The exact text is in the delta specs.

## Human steps

None

## Delta

- `rust-show`: "Show dependency readiness" covers waiting changes, and "Show status and next step" says when no task runs.

Both tasks change `model.rs` and `show_waiting.rs`, the second after the first.
