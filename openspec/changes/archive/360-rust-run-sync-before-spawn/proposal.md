---
title: Rust osq run merges the default branch before a first task and before a retried attempt
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-sync, rust-storage, rust-vcs, rust-config, watcher-and-harness]
---
## Goal

Rust `osq run` starts a task on a branch that may be hours behind the
default branch, so the executor works on stale code and a conflict shows up
only at land. The TypeScript watcher syncs first ("Watcher sync"); Rust run
should too, through the sync kernel, at the same point and under the same
conditions: before a change's first task, and before any attempt after the
first. A stop halts the change as a worktree halt, and a stacked dependent
whose dependency has not landed is left alone.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy, every workspace test and the mutation
check on the lines the change touches. The run feature's new `run_sync.rs`
proves each scenario of rust-run "Run sync" in scratch repositories, and the
existing worktree tests prove a run whose default branch has not moved
behaves as before.

## Non-goals

- Syncing before archive; `rust-archive-sync-before-archive` does that.
- The trial merge each pass, and the loop.
- Progress lines while the sync runs; `rust-command-stderr` decides where
  progress goes.
- Stacked dependents beyond waiting: Rust run does not cut or re-cut a stack.
- TypeScript's watcher.

## Surface

- Changed: Rust `osq run` on a worktree change can halt it with `sync_conflict`, `requirement_changed`, `sync_verify_red` or `sync_failed`, and commits `osq: <id> sync <default branch>` on the change's branch when the default branch moved.

## Decisions

- ADR 003: the sync commit is osq's own write on the change's branch through the sync kernel; the executor still never runs git.
- ADR 022: the run feature calls the sync kernel, as land and approve do; it calls no other feature, and reads stacked-on folders through rust-storage `read_land_facts`.
- ADR 023: the sync step is one small named function in its own module, called from `after_lock`.
- ADR 024: the new public behaviour is tagged `Implements: rust-run/run-sync`, and each test names its `Covers:` scenario.
- ADR 025: the halt marker and `regressed` event keep TypeScript's format; the sync commit is the sync kernel's.
- ADR 026: no OpenSpec code changes.
- ADR 027: no scheduling changes.
- ADR 028: `run` keeps its command shape and error type.
- ADR 029: the sync reads the config's `vcs`, `timeouts` and `limits` as loaded; no new key.
- ADR 030: no reaction; the sync is a gate inside the run step.
- ADR 031: the sync is a gate in the run feature, not loop code.

## Assumptions

- The stacked check reads only `.run/stacked-on` and asks whether the default branch holds `openspec/changes/archive/<folder>`. TypeScript's `awaitedDependencies` also reads `depends_on` and skips a dependency that is neither approved nor archived; Rust approve writes every awaited dependency to `.run/stacked-on`, so the two agree for changes Rust approves.
- The run test repositories today start on `master` and commit the change on it before cutting the worktree, so `main` moves after the cut. Task 1 makes them start on `main` and commit the change only on the worktree's branch; otherwise every existing worktree test would sync and fail. No existing test asserts on the checkout's commits.
- The sync runs while the task's running lock is held, after the approval check, so a second `run` of the same task cannot sync at the same time.

## Contract

The delta below holds the contract: rust-run "Run sync" (added), and
"Worktree halt" and "Worktree run" (modified).

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-run/spec.md`: ADDED "Run sync"; MODIFIED "Worktree halt" (the four sync reasons) and "Worktree run" (the test repository's default branch never holds the change; scenarios kept).

One task; no file is shared.
