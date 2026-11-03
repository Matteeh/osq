---
title: Rust osq reject withdraws a stacked approval
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [spec-lint-and-approve, rust-storage, rust-vcs]
---
## Goal

Rust approve can stack a change on the approved changes it overlaps (342),
but Rust reject lists the checkout and the worktrees only, so it cannot
find a stacked approval. Rejecting a halted stacked change now works in
Rust as in TypeScript: the stacked copy goes back into the checkout as a
draft, the stacked approval is removed, and the same lines print.

## Verify

`sh scripts/verify-rust.sh` runs the format check, clippy with pedantic
lints, every Rust test and the mutation check on the lines this change
touches. The new test compares Rust's output and files with goldens that
TypeScript's `dist` printed on scratch repositories.

## Non-goals

- Running stacked changes.
- Sync and message for stacked changes.
- Rejecting with git off, where nothing is ever stacked.

## Surface

- Changed: Rust `osq reject <id>` finds a stacked approval and prints `  Withdrew stacked approval: <path>` and `  Restored draft: openspec/changes/<folder>`, as TypeScript does.

## Decisions

- ADR 003: withdrawing a stacked approval runs no git write; a stacked approval has no branch.
- ADR 022: reject stays in the approve crate and reuses the crate's own stacked-folder listing; no feature calls another.
- ADR 023: the withdrawal is one small module with named steps.
- ADR 024: each new function carries `Implements:` tags, and the test names its scenario.
- ADR 025: the restored draft keeps today's files; goldens are TypeScript's output.
- ADR 026: no OpenSpec changes.
- ADR 027: no scheduling changes.
- ADR 028: reject's command shape is unchanged.
- ADR 029: the stacked root comes from the config's `vcs` as for approve.
- ADR 030: a withdrawn stacked approval appends no event, as in TypeScript.
- ADR 031: reject is a command; no loop changes.
- ADR 032: no runtime changes.

## Assumptions

- A stacked change follows the same eligibility as any other: a healthy one is refused and a halted one is withdrawn, as `tests/reject-worktree.test.ts` shows for TypeScript.
- The goldens are printed once from `dist` with a print script kept in the fixture folder, as `reject-worktree-golden` is.

## Contract

The delta below holds the contract: rust-approve ADDED "Stacked rejection"
and MODIFIED "Worktree rejection", whose tree list now holds the stacked
folders.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-approve/spec.md`: ADDED "Stacked rejection"; MODIFIED "Worktree rejection", only its "no stacked folders" clause.
