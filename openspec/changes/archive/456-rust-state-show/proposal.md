---
title: What osq shows about a change comes from storage
depends_on: ["453"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

`show`, `status`, `inbox`, the graph and `capability` ask the storage kernel
what osq recorded about a change, and no longer open its files. A database can
then take the place of the files without a change in these features. This is
part of step 1 of ADR 035 section 6.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The whole change was tried in a copy of main on 2026-12-30. Clippy is clean, and
the tests of storage, linter, show, inbox, capability, the CLI and the server
pass, with the corpus test of the state names. Against the installed osq, the
output of `show` is the same for 156 changes, and so are `status`, `inbox` and
the graph, report and docs documents of this repository. The other corpus tests
did not run on the copy.
The mutation check ran on every line this changes in the copy: none was missed.

## Non-goals

- A database, or a new stored format.
- Any change to what a command prints or a document holds.
- Writing records. The features that write them move in later changes.
- Plan files such as `proposal.md` and `tasks/<n>.md`, which stay in git.

## Surface

None

## Decisions

- ADR 003: nothing here writes, and no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands use the same readers.
- ADR 016: the door is in the storage kernel, which features may use.
- ADR 017: no language is touched.
- ADR 022: features depend on the storage kernel, as before.
- ADR 023: one enum and six methods on the type that already names a change.
- ADR 024: no link rule changes.
- ADR 025: no file changes its place or format.
- ADR 026: parsing a record's text stays where it is.
- ADR 027: scheduling is not touched.
- ADR 028: no command or operation changes.
- ADR 029: there is no new setting.
- ADR 030: events are read, and none is added.
- ADR 031: the loop is not touched.
- ADR 032: the readers are plain functions, with no async.
- ADR 033: autopilot is not touched.
- ADR 034: section 4 asks that only storage knows osq's state, and four features now follow it.
- ADR 035: this is part of step 1 of section 6. `path_in` goes away when records leave git.

## Assumptions

- No file under `.run/events/` has a second dot in its name before `jsonl`, and none has a name that is not UTF-8.
- Runs after 453, because both change `graph/change.rs` in show.

## Contract

The exact text is in the two delta specs.

## Human steps

None

## Delta

- `specs/rust-storage/spec.md`: the records and the event streams of a change.
- `specs/rust-linter/spec.md`: the features that name no state.

No two tasks share a file.
