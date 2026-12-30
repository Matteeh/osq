---
title: A busy machine no longer fails the server stop test
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

The test `server_stops` passes while other checks run, so it no longer kills
good attempts.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The fix was tried in a copy of the repository on 2026-12-31: both service tests of
the crate pass.

## Non-goals

- What `osq server stop` does.
- Other tests.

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
- ADR 031: the order of the loop is not touched.
- ADR 032: no async code is added.
- ADR 033: autopilot is not touched.
- ADR 034: no state name is added outside storage.
- ADR 035: no record changes.

## Assumptions

- A busy machine delays the end of the one-second wait by less than three seconds.

## Contract

The exact text is in the delta specs.

## Human steps

None

## Delta

- `rust-watch`: the scenario "Server stops" says how much longer its second stand-in works.

No two tasks share a file.
