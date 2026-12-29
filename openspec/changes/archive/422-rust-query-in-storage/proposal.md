---
title: osq query reads the history through storage, the only crate that knows SQLite
depends_on: ["420"]
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [cli-foundation, spec-lint-and-approve]
---
## Goal

osq's state is moving to a database (ADR 035), and the crate that will hold it is
the storage kernel. Today the report feature opens the history database itself, for
`osq query`. This change moves that behind one storage call, and a gate keeps
SQLite inside storage from then on.

`osq query` prints the same bytes as before.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines. `pnpm verify` runs
once as the change's `check`, because the last task edits a TypeScript test.

Tasks 1 and 2 and the gate were built in a throwaway clone on 2026-12-28, on top of
420. The tests of both crates passed, those against TypeScript's output unchanged.
The mutation check found nothing either, but its parallel jobs shared one build folder,
which was found on 2026-12-29 to hide missed mutants. A task may therefore still meet
one; a new case in its own test file is then the way out, as AGENTS.md says.

## Non-goals

- Updating the history instead of rebuilding it on each query: `rust-read-model-updates`.
- Moving the report feature's other reads.
- A new table, column or refusal.

## Surface

None

## Decisions

- ADR 022: the history database stays a cache built from the files. Its crate is storage, which already builds it.
- ADR 023: the query gets its own file in storage, with one file each for the tables and the checks.
- ADR 024: each public item names its `Implements:`, and each new test its `Covers:`.
- ADR 025: the cache folder, its files and the table list keep their names and content.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: the `query` command keeps its name, arguments and output.
- ADR 029: no config key is added.
- ADR 030: unchanged. A query makes no event.
- ADR 031: unchanged. A query takes no lock.
- ADR 032: everything stays synchronous.
- ADR 033: unchanged.
- ADR 034: this is the row "Only the storage kernel depends on `rusqlite`" of its table, and the gate joins its `checks`.
- ADR 035: a query is one more thing that reaches the database only through storage.

## Assumptions

- A query's whole result is now read before it is printed. It already was collected into one text, so memory use stays about the same.
- `osq query` stays a command that takes SQL. With another database, SQL's dialect would change with it; the table list is what osq promises.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-storage/spec.md`: ADDED History tables, History query, History query refusals and SQLite only in storage.
- `specs/rust-report/spec.md`: MODIFIED Query rows, which names the storage call.
- `specs/rust-core/spec.md`: MODIFIED Rust rebuild decisions, on top of 420's text: one more check for ADR 034.

No two tasks share a file.
