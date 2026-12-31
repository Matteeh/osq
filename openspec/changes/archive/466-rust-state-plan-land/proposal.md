---
title: Landing and git reach state through storage
depends_on: ["456"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

The land feature and the vcs kernel ask the storage kernel what osq recorded
about a change. They no longer name its files. This is part of step 1 of ADR 035 section 6, which lets a
database take the place of the files.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

This was tried together with the plan feature's part in a copy of main with 456
on 2026-12-30. Clippy is clean, and the 741 tests of storage, vcs, plan, land, linter, sync and loop
pass, with the corpus test of the state names. The mutation check ran on every
line this changes: none was missed. The other corpus tests did not run on the
copy.

## Non-goals

- A database, or a new stored format.
- Plan files such as `proposal.md` and `tasks/<n>.md`, which stay in git.
- Any change to what a command prints or to the bytes osq writes.
- The plan feature, which moves after another change to it has landed. Storage already gets the names it will need.
- Run, retry, approve, archive, sync and the loop, which move in later changes.

## Surface

None

## Decisions

- ADR 003: git is asked for the same paths as before.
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
- ADR 033: approving a queue still clears the autopilot stop, now through storage.
- ADR 034: section 4 asks that only storage knows osq's state, and more crates now follow it.
- ADR 035: this is part of step 1 of section 6. `path_in` goes away when records leave git.

## Assumptions

- The land command calls a change approved when its approval exists. Today it does so also when the approval is a link to a missing file, which osq never writes.
- The vcs kernel already depends on the storage kernel.
- 457 and 465 also edit `src/lib.rs` and `src/read/mod.rs` of the storage kernel, so osq stacks this change on them.
- The trial was moved onto main with 453 and 460 on 2026-12-31 and still builds.

## Contract

The exact text is in the 2 delta specs.

## Human steps

None

## Delta

- `specs/rust-storage/spec.md`: four more records, which paths are state, and the removal of an autopilot stop.
- `specs/rust-linter/spec.md`: the crates that name no state.

No two tasks share a file.
