---
title: Commits leave out what a database keeps
depends_on: ["485"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

With a database, osq's commits hold code, specs and plan files, and no records.
Approving, running, retrying, archiving, landing and rejecting work as with
files, and a crash still never loses the commit of a finished task.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The whole change was built and checked before this plan: every test passes, and approving, running, retrying, archiving, landing and rejecting print the same with files and with a database.

## Non-goals

- Plan files. They stay in git and in the land commit for now.
- A command that moves a project.

## Surface

None

## Decisions

- ADR 003: only osq writes git, history is never rewritten, and one land commit per change stays. ADR 035 section 9 lets records leave the commits.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands use the same code.
- ADR 016: the door is in the storage kernel, which features and kernels may use.
- ADR 017: no language is touched.
- ADR 022: crates depend on the storage kernel, as before.
- ADR 023: the vcs kernel asks storage which paths are state, as its dependency state does already.
- ADR 024: no link rule changes.
- ADR 025: files keep their place and format.
- ADR 026: parsing a record's text stays where it is.
- ADR 027: scheduling is not touched.
- ADR 028: no command or operation changes.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the order of the passes is not touched.
- ADR 032: the calls are plain functions, with no async.
- ADR 033: autopilot keeps its rules.
- ADR 034: section 4 asks that only storage knows osq's state, and more crates now follow it.
- ADR 035: section 1: records are not in git once a database keeps them.

## Assumptions

- A commit without a file is left out and not made empty, so a dead task leaves no commit in git. Its event and record say what happened.
- A crash between a commit and its note makes the next run commit again, which then has nothing to add and only writes the note.

## Contract

The exact text is in the 4 delta specs.

## Human steps

None

## Delta

- `specs/rust-storage/spec.md`: notes of the commits that were made.
- `specs/rust-vcs/spec.md`: commits and reads without state.
- `specs/rust-run/spec.md`: finding a missing commit.
- `specs/rust-approve/spec.md`: the setting in a stacked copy.

No two tasks share a file.
