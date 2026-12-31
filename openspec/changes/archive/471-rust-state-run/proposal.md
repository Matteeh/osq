---
title: A run reads and writes its records through storage
depends_on: ["466"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

The run feature asks the storage kernel for what osq recorded about a change,
and writes records, events, kept attempts and task locks through it. It no
longer names their files. This is part of step 1 of ADR 035 section 6, which
lets a database take the place of the files.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The whole change was tried in a copy of main on 2026-12-30. Clippy is clean, the
tests of the workspace and the corpus test of the state names pass. The mutation
check judged 171 of 194 changed places. Four had no test, and the delta's
scenarios now cover them.

## Non-goals

- A database, or a new stored format.
- Plan files such as `proposal.md` and `tasks/<n>.md`, which stay in git.
- Any change to the bytes osq writes when everything works.
- Retry, approve, archive, sync and the loop, which move in later changes.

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
- ADR 027: the texts and the order of a run stay.
- ADR 028: no command or operation changes.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the order of the loop is not touched.
- ADR 032: the calls are plain functions, with no async.
- ADR 033: autopilot keeps its rules.
- ADR 034: section 4 asks that only storage knows osq's state, and more crates now follow it.
- ADR 035: this is part of step 1 of section 6, and section 2 keeps the working files as files. `path_in` goes away when records leave git.

## Assumptions

- Three failure texts of a run change a little, and no spec names them: a halt that cannot be cleared says `cannot keep <path>`, a folder that cannot be created names the file it is for, and a halt that cannot be read has no operating system error after its path.
- A run still names one state file: `prompt/lines.rs` tells the agent where to write its result.

## Contract

The exact text is in the 1 delta specs.

## Human steps

None

## Delta

- `specs/rust-storage/spec.md`: two more records and their paths, writing them, keeping an attempt, holding a task, and the working files of a run.

Tasks 1 and 2 share `src/lib.rs` and `src/state.rs` of the storage kernel. Tasks 3 and 4 share the source of the run feature.
