---
title: The loop, sync and archive reach state through storage
depends_on: ["481"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

The loop kernel, the sync kernel and the archive feature ask the storage kernel
for what osq recorded about a change, and write through it. After this change
no crate but storage knows which files hold osq's state. This ends step 1 of
ADR 035 section 6, which lets a database take the place of the files.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The whole change was tried in a copy of main on 2026-12-31. Clippy is clean and
every test of the workspace passes, with the corpus test of the state names.

## Non-goals

- A database, or a new stored format.
- Plan files such as `proposal.md` and `tasks/<n>.md`, which stay in git.
- The texts that tell an agent to write `.run/results/<n>.md`. The agent works with files, so those texts stay in core, run, harnesses and the linter.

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
- ADR 035: this is part of step 1 of section 6. `path_in` goes away when records leave git.

## Assumptions

- Three failure texts change a little, and no spec names them: when the archive cannot write a halt, when a stopped archive cannot be put back, and when a sync cannot record its stop.
- A running record that is valid JSON with a nested value now reads as a run. osq never writes one.

## Contract

The exact text is in the 2 delta specs.

## Human steps

None

## Delta

- `specs/rust-storage/spec.md`: what runs in a change, event files a reader goes on in, the watched folder, two records and `remove`.
- `specs/rust-linter/spec.md`: which crates may still name state, and why.

Tasks 2, 3 and 4 use what task 1 adds, and no two tasks share a file.
