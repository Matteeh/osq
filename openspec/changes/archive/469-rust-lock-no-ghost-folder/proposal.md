---
title: An archived change's old folder never comes back
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

`osq land` accepts every change that has archived. Taking a change's lock no
longer makes the folder of a change that was moved away.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The fix was tried in a copy of the repository on 2026-12-31: clippy is clean for
both crates, and every workspace test passes.

## Non-goals

- Who may hold the lock, and how long a command waits for it.
- Cleaning up a folder an earlier osq left behind.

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
- ADR 030: delivery still runs once per change and event; a change that moved is delivered to where it is listed next.
- ADR 031: the lock and its rules stay as they are for a change that exists.
- ADR 032: no async code is added.
- ADR 033: autopilot is not touched.
- ADR 034: the lock file stays behind storage.
- ADR 035: no record changes.

## Assumptions

- Only the archive and a rejection move a change folder, and both move it within one file system.

## Contract

The exact text is in the delta specs.

## Human steps

None

## Delta

- `rust-storage`: "Change lock file" never makes the change folder.
- `rust-loop`: "Delivery lock" passes over a change that moved, and "Change lock" says the folder is never made.

No two tasks share a file.
