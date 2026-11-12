---
title: A conflict the Rust loop finds reopens the owning tasks or stops the change for planning
depends_on: ["385", "387"]
verify: sh scripts/verify-rust.sh
check: node --import tsx --import ./tests/git-test-env.ts --test tests/rust-adrs.test.ts
features:
  reads: [rust-loop, rust-sync, rust-vcs, rust-approve, rust-run, rust-storage, rust-config, cli-foundation, spec-lint-and-approve]
---
## Goal

The Rust loop trial-merges every running change each pass and records
`conflict_found`, and then nothing happens: the change runs on and fails at
land. ADR 031 section 4 says what must follow. With this change the retry
feature reacts to `conflict_found`: for a conflict with the default branch
it takes the default branch into the change, gives the conflicted files
the default branch's version and reopens the task that owns them and every
done task after it, or, when no task owns a conflicted file, stops the
change for planning. So a conflict costs the rerun of some tasks, not a
failed land.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy, every workspace test and the mutation
check on the lines the change touches. The retry feature's new
`retry_conflict.rs` and `retry_conflict_reopen.rs` build each conflict in a
git repository with an osq worktree and call `react`. The `check` runs the
ADR test, which proves ADR 031's new check files exist.

## Non-goals

- The steering planner that replans a stopped change.
- Conflicts found at land or at archive; both already stop on them.
- Merging a change that has not landed into another change.
- Any change to what the loop records, or to `osq approve`'s own conflict reopen.
- Moving approve's conflict rules into a kernel; the retry feature holds its own copy, as features do for small helpers (ADR 022).

## Surface

- Changed: under the Rust loop, a running change that conflicts with the default branch in files its tasks own is synced by itself, and the owning task and every done task after it run again; their `retry` events hold the reason `sync_conflict`.
- Changed: a running change that conflicts with the default branch in its own change folder, or in a file no task's scope holds, is stopped with `.run/regressed/change.md` holding `reason: sync_conflict` and the message that names `osq plan <id>`.

## Decisions

- ADR 003: the sync kernel alone writes the change's branch; the reaction never touches the default branch or the human's checkout.
- ADR 006: which tasks reopen is a deterministic rule over task scopes and conflicted paths; no model is asked.
- ADR 022: the retry feature calls the sync, vcs, specs and storage kernels and no other feature; it does not call approve, and holds its own copy of the reopen rules.
- ADR 023: the reaction is small named functions in a `conflict` module under `src/retry/`.
- ADR 024: new code is tagged `Implements: rust-retry/conflict-reaction`, and each test names its `Covers:` scenario.
- ADR 025: the stop marker, the `regressed` event, the retained done markers and the `retry` events keep the format approve already writes.
- ADR 026: no spec parsing changes.
- ADR 027: no scheduling changes; a reopened task starts by the same rule.
- ADR 028: `RetryFeature` keeps its one command; only `reacts_to` and `react` grow.
- ADR 029: no config key is added.
- ADR 030: the reaction is safe to rerun: a handled conflict no longer shows in the trial merge, and a stopped change holds its marker.
- ADR 031: this is section 4's reaction, in the retry feature; the loop gains no step. The ADR's checks name the two new tests.
- ADR 032: the reaction is synchronous and runs on the thread that delivers, under the change's lock, so never while a task of that change runs.

## Assumptions

- How a conflict against a change that has not landed waits: the reaction passes over an event whose `against` is another change's branch. When that change lands, the next pass's trial merge finds the same conflict against the default branch and records a new `conflict_found`, which the reaction handles. If the yielding change finishes first, its archive sync meets the conflict and stops as today.
- The reaction acts on the conflict the trial merge shows when it runs, not on the paths the event recorded, because the default branch may have moved since the pass.
- The sync runs with `verify: false`, as approve's does: the reopened tasks run again, and the kept tasks before them do not own the conflicted files. A kept task that the default branch broke some other way is caught by the change verify after the next task, or at archive.
- A stop the reaction records is not a reaction failure. It shows in `osq show` and the inbox as any stopped change does, and not as a line in the watch log.
- The reopened tasks start from the default branch's version of the conflicted files, so the executor redoes that work on top of what landed. Nothing tries to keep the change's side of a conflicted file.
- The reaction waits while a task of the change runs, since delivery passes over a locked change; it handles the conflict when that task ends.
- 387 has landed, so ADR 031's checks on the default branch already end with the archive feature's two tests, and the rust-core delta is written against that text. Approval merges the default branch into this change's branch before any task runs.

## Contract

The deltas below hold the contract: rust-retry "Conflict reaction" (added)
and "Approval reaction" (modified: `reacts_to` also gives
`EventKind::ConflictFound`), and rust-core "Rust rebuild decisions"
(modified: ADR 031 names two more checks).

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-retry/spec.md`: ADDED "Conflict reaction"; MODIFIED "Approval reaction".
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions".

Three tasks. Task 2 extends files task 1 creates:
`crates/features/retry/src/retry/conflict.rs` and files under
`crates/features/retry/src/retry/conflict/`. Both tasks scope them, so the
watcher recertifies task 1 by itself. Task 2 uses task 1's
`tests/conflict_support/mod.rs` without changing it.
