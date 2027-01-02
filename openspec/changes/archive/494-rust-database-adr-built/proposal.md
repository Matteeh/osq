---
title: ADR 035 says what the database does today
depends_on: ["493"]
verify: pnpm verify
features:
  reads: []
---
## Goal

ADR 035 and the code say the same before the first project moves to the
database. The first version leaves parts of the decision for later, and an
amendment names each of them.

## Verify

`pnpm verify`

It runs the typechecks, the build, every TypeScript test with the ADR tests, and the lint.

Each line of the new table was read in the code on 2027-01-02.

## Non-goals

- A new decision. Nothing that was decided is dropped.
- A change of any code.

## Surface

None

## Decisions

- ADR 003: no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands use the same code.
- ADR 016: the ADR test belongs to rust-core.
- ADR 017: no language is touched.
- ADR 022: no crate changes.
- ADR 023: no crate changes.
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
- ADR 035: this change amends it.

## Assumptions

- The parts that are left out each need a change of their own, and none is queued yet.

## Contract

The exact text is in the delta spec.

## Human steps

None

## Delta

- `rust-core`: the list of tests that ADR 035 names.

There is one task.
