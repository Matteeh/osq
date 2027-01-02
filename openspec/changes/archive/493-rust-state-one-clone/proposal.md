---
title: One clone on a computer owns a project's state
depends_on: ["492"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

Two clones of a project on one computer never work on the same database. Both
have its id from `osq.toml`, so without this they would give the same change
number twice and run the same tasks. ADR 035 section 3 asks for it.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was built and tried on 2027-01-02 on top of 492: clippy is clean, every
Rust test passes, and of 7 mutants none is missed.

## Non-goals

- Forwarding commands from another clone to the owner.
- A check in each read and write, since every command and operation already passes the state check.

## Surface

None

## Decisions

- ADR 003: no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands use the same code.
- ADR 016: the door is in the storage kernel, which features and kernels may use.
- ADR 017: no language is touched.
- ADR 022: crates depend on the storage kernel, as before.
- ADR 023: the check is a method of the type that is the open database.
- ADR 024: no link rule changes.
- ADR 025: no file changes its place or format.
- ADR 026: parsing a record's text stays where it is.
- ADR 027: scheduling is not touched.
- ADR 028: no command or operation changes.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the order of the loop is not touched.
- ADR 032: the calls are plain functions, with no async.
- ADR 033: autopilot keeps its rules.
- ADR 034: section 4 asks that only storage knows osq's state, and more crates now follow it.
- ADR 035: section 3 says one clone owns the state at a time.

## Assumptions

- No database of a released osq exists yet, so the new table needs no new table version.
- The copy of a waiting change is a plain folder that no command starts in, so it is never taken for a clone.

## Contract

The exact text is in the delta spec.

## Human steps

None

## Delta

- `rust-storage`: who owns a database, and what another clone is told.

There is one task.
