---
title: Slow machines no longer kill good changes
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

A change does not die or halt because the machine is busy: four tests wait long
enough, and git has a minute in this repository.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

## Non-goals

- Retrying failed tests.
- A new default time limit for other projects.
- What osq does with the files of an attempt whose commit timed out.

## Surface

`osq.toml` and `osq.config.ts` of this repository set `gitSeconds = 60`.

## Decisions

- ADR 003: osq alone still runs git; only its time limit in this repository grows.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: nothing on the server changes.
- ADR 016: each edit stays in the folder of the capability that owns it.
- ADR 017: no language is touched.
- ADR 022: no crate gains a dependency.
- ADR 023: no public item changes.
- ADR 024: each test keeps its Covers line.
- ADR 025: `osq.toml` stays written by hand and equal to `osq.config.ts`.
- ADR 026: no parser changes.
- ADR 027: scheduling is not touched.
- ADR 028: no command changes.
- ADR 029: the setting exists already.
- ADR 030: no event kind is added.
- ADR 031: the loop is not touched.
- ADR 032: no async code is added.
- ADR 033: autopilot is not touched.
- ADR 034: state is not touched.
- ADR 035: state is not touched.

## Assumptions

- A busy machine runs these tests up to ten times slower, as measured on 2026-12-30.

## Contract

The exact text is in the two delta specs.

## Human steps

None

## Delta

- `rust-archive`: the scenario "Command that times out" gives the archive twenty seconds instead of four.
- `rust-harnesses`: the scenario "Verify record while running" waits for the record instead of sleeping.

No two tasks share a file.
