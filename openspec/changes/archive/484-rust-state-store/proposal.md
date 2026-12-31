---
title: Storage reads and writes state in one place
depends_on: ["483"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

Inside the storage kernel, one module opens the files of osq's state. A later
change puts a database behind that module, and nothing else has to know. This
starts step 3 of ADR 035 section 6.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The whole change was tried in a copy of main on 2026-12-31. Clippy is clean and
every test of the workspace passes. The mutation check found one line no test
checked, and task 2 adds that test.

## Non-goals

- A database, or a new stored format.
- Plan files such as `proposal.md` and `tasks/<n>.md`, which stay in git.
- Speed. Every read stays as it is.
- Reading plan files through the new module.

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
- ADR 023: the calls are methods on the type that already names a change.
- ADR 024: no link rule changes.
- ADR 025: no file changes its place or format, and the module is where a later format changes.
- ADR 026: parsing a record's text stays where it is.
- ADR 027: scheduling is not touched.
- ADR 028: no command or operation changes.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the order of the loop is not touched.
- ADR 032: the calls are plain functions, with no async.
- ADR 033: autopilot keeps its rules.
- ADR 034: section 4 asks that only storage knows osq's state, and more crates now follow it.
- ADR 035: this is part of step 1 of section 6. `path_in` goes away when records leave git.

## Assumptions

- When the folder `.run/done/` cannot be created, the error names the done marker and not its folder. No spec names that text.
- When a file is in the place of the folder `.run/events`, which osq never makes, reading the change is an error. Today it reads as a change without events.
- Names in a folder that are not UTF-8 are passed over, as today.

## Contract

The exact text is in the 1 delta specs.

## Human steps

None

## Delta

- `specs/rust-storage/spec.md`: the module, the test that holds the crate to it, and events that cannot be listed.

Tasks 2 and 3 use the module of task 1. Tasks 1 and 2 share its file, src/files.rs.
