---
title: Approving and rejecting reach state through storage
depends_on: ["480"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

The approve feature asks the storage kernel for what osq recorded about a
change, and writes approvals, halts and rejections through it. It no longer
names state files. This is part of step 1 of ADR 035 section 6, which lets a
database take the place of the files.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The whole change was tried in a copy of main on 2026-12-31. Clippy is clean and
every test of the workspace passes, with the corpus test of the state names.

## Non-goals

- A database, or a new stored format.
- Plan files such as `proposal.md` and `tasks/<n>.md`, which stay in git.
- Archive, sync and the loop, which move in the next change.
- The approval hash of a plan, which stays the same.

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
- ADR 025: no file changes its place, and one event line gets the key order the others have.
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

- The `rejected` event line gets the key order of every other event. Its values stay the same, and readers parse JSON, so the order means nothing to them.
- Three failure texts change a little, and no spec names them: an approval that cannot be written says `cannot write the approval of <folder>`, a task that cannot be reopened says `cannot reopen task <n>`, and a halt names the file it is for when its folder cannot be created.

## Contract

The exact text is in the 3 delta specs.

## Human steps

None

## Delta

- `specs/rust-storage/spec.md`: the approver record, and a change that becomes a draft again.
- `specs/rust-approve/spec.md`: the key order of the `rejected` event line.
- `specs/rust-linter/spec.md`: the crates that name no state.

No two tasks share a file.
