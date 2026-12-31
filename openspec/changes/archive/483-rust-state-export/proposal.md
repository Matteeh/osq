---
title: osq export writes a project's state as plain files
depends_on: ["482"]
verify: sh scripts/verify-rust.sh
creates:
  - name: rust-export
    group: rust
features:
  reads: []
---
## Goal

`osq export <folder>` writes everything osq knows about a project as plain files
in today's layout, archive included. Nobody is ever locked in, and the move to a
database has a way back. This is step 2 of ADR 035 section 6. The files come
from the storage kernel, so the command keeps working when a database holds the
state.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The command was built in a copy of the repository on 2026-12-31. All tests pass,
and the mutation check leaves no missed mutant. On this repository it wrote all
12,703 files that git tracks under `openspec/changes/`, byte for byte, except 13
old `delivery.lock` files.

## Non-goals

- A database, or a new stored format.
- Plan files such as `proposal.md` and `tasks/<n>.md`, which stay in git.
- Import and backups.
- Exporting specs, decisions or code, which git has.

## Surface

A new command, `osq export <folder>`, and a page of the docs that describes what it writes.

## Decisions

- ADR 003: no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: `export` runs on the machine that has the project, so its access is `Local`.
- ADR 016: the door is in the storage kernel, which features and kernels may use.
- ADR 017: no language is touched.
- ADR 022: the new crate is a feature and depends on core and kernels only.
- ADR 023: the crate exports the feature and nothing else.
- ADR 024: no link rule changes.
- ADR 025: no file changes its place or format.
- ADR 026: parsing a record's text stays where it is.
- ADR 027: scheduling is not touched.
- ADR 028: the command is a `Feature` in the registry.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the order of the loop is not touched.
- ADR 032: the calls are plain functions, with no async.
- ADR 033: autopilot keeps its rules.
- ADR 034: the feature gets every state file from storage.
- ADR 035: this is step 2 of section 6, the way out that section 7 asks for.

## Assumptions

- A project folder has at most tens of thousands of small files, so an export reads one change at a time into memory.

## Contract

The exact text is in the 3 delta specs.

## Human steps

None

## Delta

- `specs/rust-export/spec.md`: the new capability, with the command and what it writes.
- `specs/rust-storage/spec.md`: every file of a change and of a project.
- `specs/rust-cli/spec.md`: the command in the registry, the reference and the access table.

No two tasks share a file.
