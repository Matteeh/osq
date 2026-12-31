---
title: A waiting change that halts can go on
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

A change that waits for another one never halts because osq is moving that other
one to its branch. When it does halt, `osq retry <id> change` and
`osq approve <id>` both find it, as the halt's own text promises.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The three fixes were tried together in a copy of the repository on 2026-12-31:
clippy is clean, and the tests of the vcs, approve and retry crates pass.

## Non-goals

- The order in which changes run.
- `osq status` naming the wrong change a waiting change waits for.
- A record of the approval in the middle of a cut; the stacked copy is that record.

## Surface

`osq retry <id> change` and `osq approve <id>` accept a waiting change that halted. One new refusal names the retry.

## Decisions

- ADR 003: a cut still keeps its branch and worktree; only reads of git change.
- ADR 006: nothing here asks a model.
- ADR 007: no role's environment changes.
- ADR 014: the server and the local commands use the same code.
- ADR 016: each edit stays in the folder of the capability that owns it.
- ADR 017: no language is touched.
- ADR 022: no crate gains a dependency.
- ADR 023: no public signature changes.
- ADR 024: each new test and function carries its link line.
- ADR 025: no file changes its place or format.
- ADR 026: no parser changes.
- ADR 027: a change behind a change that is being moved keeps waiting.
- ADR 028: no command is added.
- ADR 029: there is no new setting.
- ADR 030: no event kind is added.
- ADR 031: the order of the loop is not touched.
- ADR 032: no async code is added.
- ADR 033: autopilot is not touched.
- ADR 034: the halt is read with `ChangeState`, so no state name is added.
- ADR 035: no record changes.

## Assumptions

- A cut commits the approval on the branch before it removes the stacked copy, as `cut/stack.rs` does today.

## Contract

The exact text is in the delta specs.

## Human steps

None

## Delta

- `rust-vcs`: "Dependency state" trusts the stacked approval while the branch has none.
- `rust-retry`: "Active worktree retry" also looks at waiting changes, and "Plan edits refusal" passes over them.
- `rust-approve`: "Approve lookup" reopens a halted waiting change, as the new "Halted stacked approval" says.

No two tasks share a file.
