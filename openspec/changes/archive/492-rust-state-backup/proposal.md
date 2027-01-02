---
title: A database has a backup of every day it changed
depends_on: ["486"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

Git no longer backs up the state of a project that keeps it in a database. So osq
copies the database once a day when something changed, keeps the newest copies,
and says where they are when the database is missing. This is ADR 035 section 7.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was built on top of 486 and tried on 2027-01-02: clippy is clean, every
Rust test passes, and of the 51 mutants of this change and its sister none is
missed.

## Non-goals

- Plan files such as `proposal.md` and `tasks/<n>.md`, which stay in git.
- A command that puts a backup back.
- A backup before a table upgrade. There is one table version, so the first change that adds another brings it.

## Surface

`osq doctor` has one more line, and `osq.toml` two more keys.

## Decisions

- ADR 003: no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands use the same code.
- ADR 016: the door is in the storage kernel, which features and kernels may use.
- ADR 017: no language is touched.
- ADR 022: crates depend on the storage kernel, as before.
- ADR 023: one struct says the rule, and the functions take it.
- ADR 024: no link rule changes.
- ADR 025: no file changes its place or format.
- ADR 026: parsing a record's text stays where it is.
- ADR 027: scheduling is not touched.
- ADR 028: no command or operation changes.
- ADR 029: two keys of `[state]`, with their default in the config kernel.
- ADR 030: no event kind is added.
- ADR 031: a pass makes the backup at the end of its delivery step, and no step moves.
- ADR 032: the calls are plain functions, with no async.
- ADR 033: autopilot keeps its rules.
- ADR 034: section 4 asks that only storage knows osq's state, and more crates now follow it.
- ADR 035: section 7 describes the backups, and section 2 where the database is.

## Assumptions

- A backup of a day may miss what was written later that day. The next day has it.
- This repository has 250 MB of state, so five backups are 1.2 GB. Smaller projects need far less.

## Contract

The exact text is in the 5 delta specs.

## Human steps

None

## Delta

- `specs/rust-config/spec.md`: two keys.
- `specs/rust-storage/spec.md`: the backups and what a missing database says.
- `specs/rust-vcs/spec.md`: a function that is there becomes public.
- `specs/rust-loop/spec.md`: when they are made.
- `specs/rust-doctor/spec.md`: the line about their disk.

No two tasks share a file.
