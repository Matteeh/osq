---
title: osq lint works in a project without Rust
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

`osq lint` checks the changes of a project that has no `Cargo.toml`. Today it
stops with `lint failed: <root>/Cargo.toml: No such file or directory`.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines. Task 2 changes one
TypeScript test, which its own verify runs.

The fix was tried in a copy of main on 2026-12-31: lint then gave its own
findings in a project with only a `package.json`.

## Non-goals

- A `Cargo.toml` without a `[workspace]` table, which stays an error.
- Link gates for other languages.

## Surface

`osq lint` works in a project without a root `Cargo.toml`.

## Decisions

- ADR 003: no git command is added.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server uses the same lint.
- ADR 016: each edit stays in the folder of the capability that owns it.
- ADR 017: a project without Rust is linted, and the Rust gates pass over it.
- ADR 022: no crate gains a dependency.
- ADR 023: no public item changes.
- ADR 024: the link rules stay, and a project without Rust has no link to check.
- ADR 025: no file changes its place.
- ADR 026: no parser changes.
- ADR 027: scheduling is not touched.
- ADR 028: no command or operation changes.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the loop is not touched.
- ADR 032: no async code is added.
- ADR 033: autopilot is not touched.
- ADR 034: state is not touched.
- ADR 035: state is not touched.

## Assumptions

- The other rules of lint do not need Rust. The trial showed this for a change with a delta.

## Contract

The exact text is in the two delta specs.

## Human steps

None

## Delta

- `rust-linter`: the link graph of a project without a `Cargo.toml` has no Rust files.
- `rust-lint`: lint checks a project without Rust.

No two tasks share a file.
