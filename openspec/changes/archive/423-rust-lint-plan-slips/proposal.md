---
title: Rust lint catches a scope over the change's own folder and a red verify that already passes
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [spec-lint-and-approve]
---
## Goal

Two planning mistakes pass `osq lint` and only show up later. All eight tasks of
404 listed the change's own delta specs in `scope`, so `osq approve` refused, and
an executor could have edited the specs a human approved. And since 300, tasks have
declared `verify_starts: red` for a verify that names only standing tests, so it
passed before any work was done. Rust lint now shows both while the plan is written.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The change was built in a throwaway clone on 2026-12-28. The lint crate's tests
passed, the existing ones unchanged, and the mutation check tested 32 mutants and
missed none.

The second check was measured on the archive since 300. Of 297 tasks that declared
`red` and have a recorded first verify, 42 started green. The check would have named
14 tasks: 12 of those started green. The other two, 344 task 1 and 376 task 26, named
standing tests that already failed. So it stays in, as a warning.

## Non-goals

- The same checks in TypeScript.
- Running a verify during lint.
- A warning for `cargo test -p <package>` with no `--test`. It names no test, and most of the lint fixture's plans use it.

## Surface

- Added: an `osq lint` error for a `scope` entry that covers the change's own folder (finding)
- Added: an `osq lint` warning for a red verify whose tests all exist (finding)

## Decisions

- ADR 022: the change stays in the lint feature.
- ADR 023: finding a verify's tests gets its own file, `tasks/starts.rs`.
- ADR 024: the new public items name their `Implements:`, and each new test its `Covers:`.
- ADR 025: no file format changes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: the `lint` command keeps its name, arguments and output shape.
- ADR 029: no config key is added.
- ADR 030: unchanged. No event is added.
- ADR 031: unchanged. Lint takes no lock.
- ADR 032: everything stays synchronous.
- ADR 033: unchanged. A headless planner sees the new findings as it sees any other.
- ADR 034: no operation is added; a caller that lints later gets the same findings.
- ADR 035: no state name is added.

## Assumptions

- No task needs its own change folder in `scope`. The last archived one that did is older than 265; a task that copies files from there lists them in `entry`.
- A plan already approved with such a scope is not linted again unless a human approves it again.

## Contract

The delta below holds the contract.

## Human steps

None

## Delta

- `specs/rust-lint/spec.md`: ADDED Lint own folder scope and Lint red verifies.
