---
title: osq import copies a project into a database
depends_on: ["486"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

One command that a human runs copies the state files of a project into a new
database, checks that each comes back byte for byte, and says which two lines
move the project. It is step 4 of ADR 035 section 6.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was built on top of 486 and tried on 2027-01-02: clippy is clean, every
Rust test passes, and of the 51 mutants of this change and its sister none is
missed. On a copy of this repository the import copied 477 changes and 7,417
files in 18 seconds with a debug build.

## Non-goals

- Plan files such as `proposal.md` and `tasks/<n>.md`, which stay in git.
- Setting `osq.toml` or removing the state files, which is the cut-over.
- Backups, which are the change `rust-state-backup`.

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
- ADR 028: one more command of a feature that is there.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the order of the loop is not touched.
- ADR 032: the calls are plain functions, with no async.
- ADR 033: autopilot keeps its rules.
- ADR 034: the command is `Local`, so a server never runs it for another machine.
- ADR 035: section 6 describes the import and when it is refused.

## Assumptions

- The command is of the export feature, because it is the way back of `osq export` and reads the same list of changes.
- ADR 035 asks for a check of the tables against the markers. The import has no tables but the files themselves, so comparing every byte is that check.

## Contract

The exact text is in the 2 delta specs.

## Human steps

None

## Delta

- `specs/rust-export/spec.md`: the command.
- `specs/rust-cli/spec.md`: its row in two tables.

There is one task.
