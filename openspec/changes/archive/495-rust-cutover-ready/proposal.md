---
title: osq's tests work after its state leaves git
depends_on: ["493"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

When this project moves to the database, every test still passes, on a
developer's computer and on GitHub, and the TypeScript osq can do no harm.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was tried on 2027-01-02 on a copy of this repository that had moved: 7,534
files of state were out of git, and no database was there, as on GitHub. All 2,138
Rust tests, all TypeScript tests and the lint passed. Without the change 12 tests
failed there.

## Non-goals

- The move itself.
- A copy of records that are made after the commit. The tests prove the readers, and the old records hold every shape those know.

## Surface

`osq-ts` says why it stops in a project on a database.

## Decisions

- ADR 001: no config file is loaded in a new way.
- ADR 003: the script reads one old commit, and nothing writes to git.
- ADR 004: the OpenSpec validator is not called.
- ADR 005: no OpenSpec version changes.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 010: the validator is not touched.
- ADR 012: the watch service is not touched, and its command refuses like the others.
- ADR 014: the server and the local commands use the same code.
- ADR 015: the tools are not touched, and `osq-ts mcp` refuses like the others.
- ADR 016: the script belongs to rust-core and the refusal to the command line.
- ADR 017: no language is touched.
- ADR 018: auto-steer is not touched.
- ADR 019: the planner that the server starts is not touched.
- ADR 021: autopilot of the TypeScript osq is not touched.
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
- ADR 035: section 6 asks for both before the cut-over.

## Assumptions

- The commit is on main, whose history osq never rewrites (ADR 003), so it stays reachable.
- A copy is 260 MB in the target folder of each worktree that runs the tests, and `cargo clean` removes it.
- The replay of the archive no longer covers a change after the commit. Land still rebuilds the specs of each change from main.

## Contract

The exact text is in the 3 delta specs.

## Human steps

None

## Delta

- `rust-core`: where corpus tests read the archive, and what CI fetches.
- `rust-config`: the own config may end in a `[state]` table.
- `cli-foundation`: the TypeScript osq refuses a project on a database.

No two tasks share a file.
