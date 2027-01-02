---
title: One test that eats all memory no longer stops the computer
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

The mutation check gives each process it starts about 10 GB at most. A mutant
that allocates without end then fails alone. On 2026-12-31 one test used 13 of
the 15 GB of the computer and was killed.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was built and tried on 2027-01-02. All mutation checks by hand since
2026-12-31 ran under this limit, and none needed more.

## Non-goals

- A limit for agents or for normal test runs.

## Surface

None

## Decisions

- ADR 003: no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands use the same code.
- ADR 016: the script and its test belong to rust-core.
- ADR 017: no language is touched.
- ADR 022: no crate changes.
- ADR 023: no crate changes.
- ADR 024: no link rule changes.
- ADR 025: no file changes its place or format.
- ADR 026: parsing a record's text stays where it is.
- ADR 027: scheduling is not touched.
- ADR 028: no command or operation changes.
- ADR 029: the setting is an environment variable of the script, as `OSQ_MUTANTS_JOBS` is.
- ADR 030: no event kind is added.
- ADR 031: the loop is not touched.
- ADR 032: the loop is not touched.
- ADR 033: autopilot keeps its rules.
- ADR 034: no state name is added.
- ADR 035: no record changes.

## Assumptions

- The limit counts address space, which is more than the memory in use, and rustc and the tests stay under it.
- A mutant stopped this way makes its test fail, so it counts as caught.

## Contract

The exact text is in the delta spec.

## Human steps

None

## Delta

- `rust-core`: "Mutation script" limits the memory of each process, and "Code ownership" names the new test.
