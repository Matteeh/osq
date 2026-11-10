---
title: The Rust loop reaps stale locks and stray process groups it has records for
depends_on: ["380"]
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [rust-storage, rust-config, rust-vcs, cli-foundation, spec-lint-and-approve]
---
## Goal

ADR 032 section 5 makes reaping housekeeping, step 1 of every loop pass,
and limits it to what osq's records name. Today the Rust loop reaps
nothing: a task whose osq died leaves `.run/running/<task>.pid` behind, the
next pass starts a lane for it anyway, and that run is refused as already
running, every pass. A pi whose osq died can keep running too, and only
doctor's stray report shows it.

This change reaps by records. Each pass reads every active change's
running locks: a lock whose holder process is gone, or that is older than
`timeouts.staleLockSeconds`, is reaped as `crashed` or `timeout`, the
reasons TypeScript's watcher uses. The loop appends one `lock_reaped`
event and leaves the lock. The run feature reacts to that event by
recording the task dead through its own death path (marker, `dead` event
and, in a worktree, the dead commit that saves the patch) and then removes
the lock. A change whose next task still has a lock is never started
again, so a reaped task cannot restart before its death is recorded.

380's process records name the groups the loop may stop. A recorded group
whose task has no live lock is a stray: the loop stops it with `TERM`,
then `KILL` after the grace, appends `stray_stopped`, and removes the
record. A process without a record is never signalled, and doctor still
reports it.

A change lock needs no reaping. It is an OS file lock, released by the
system when its holder dies, and the next holder rewrites its record.
ADR 032's section 5 bullet about it changes to say so.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, rustdoc and every Rust test, including the
new reap event, group stop, lock reaping, stray group, pass reaping and
reaped lock tests, then cargo-mutants on the changed lines. The `check` runs
`pnpm verify` at archive and land, which holds `tests/rust-adrs.test.ts`
for ADR 032's new checks.

## Non-goals

- Auto-retry after a reaped lock; that is retry's reaction, its own item.
- Adopting a live task after a loop restart (rust-task-adoption). Until it lands, a task whose osq died is reaped, and its pi, if still alive, is stopped as a stray.
- Records of changes that are no longer active; doctor's stray report covers those processes.
- Killing an osq process that holds a stale lock; only recorded groups are signalled.
- Any change to the change lock.

## Surface

- Added: event `lock_reaped` (`task`, `reason`, `pid`, `startedAt`) in `.run/events/<task>.jsonl`, written by the Rust loop.
- Added: event `stray_stopped` (`task`, `pid`, `pgid`) in `.run/events/<task>.jsonl`, written by the Rust loop.
- Added: the Rust run feature reacts to `lock_reaped`, and writes TypeScript's reaped dead marker, `Task execution terminated by watcher reaper (<reason>).`

## Decisions

- ADR 032: the loop reaps only running locks and recorded groups (section 5), and never signals a process it has no record of. The change lock is left out because the OS releases it; task 7 says so in the ADR.
- ADR 031: reaping is housekeeping in step 1. Recording the death is follow-up work the run feature owns, so it is a reaction to `lock_reaped`, not a loop step (section 1).
- ADR 030: the reaction is safe to rerun: it acts only while the lock still matches the event and the task is neither done nor dead, and the loop appends `lock_reaped` once per lock.
- ADR 029: the stale limit and the grace come from the existing `timeouts.staleLockSeconds` and `timeouts.harnessKillGracePeriodMs`.
- ADR 025: the new events are additive lines in today's task event files, and the dead marker is TypeScript's reaped marker text.
- ADR 022: the loop kernel gains a dependency on the harnesses kernel for `read_process_record`, `process_record_alive` and `stop_process_group`, kernel to kernel; features stay apart.
- ADR 023: the reap rule is a small pure function over the lock and the check; the IO stays in thin readers and writers.
- ADR 024: every public item ends with `Implements: <capability>/<requirement>` and every test names `Covers:`.
- ADR 026: no OpenSpec change.
- ADR 027: the schedule rule is unchanged; the pass only leaves out a change whose next task holds a running lock.
- ADR 028: `RunFeature` keeps its one command and gains `reacts_to` and `react`.

## Assumptions

- `staleLockSeconds`, 2700 by default, stays above `taskTimeoutSeconds`, 1800, so a lock reaped as `timeout` belongs to a run whose own timeout already failed.
- A process's `/proc/<pid>` folder existing means the lock's holder is alive. Running locks hold no start time, so a reused pid keeps a lock until it is stale, as in TypeScript.
- TypeScript readers of task event files skip event types they do not know, as they do `conflict_found` and `lane_failed` in `change.jsonl` today.
- A pi left running by a dead osq has lost its stdout pipe, so stopping it loses no work that adoption could save today.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: MODIFIED "Event types" (`lock_reaped`, `stray_stopped`, the `DeadReason` field and the "Reap event lines" scenario) and "Rust rebuild decisions" (ADR 032's sentence and row).
- `specs/rust-harnesses/spec.md`: ADDED "Process group stop".
- `specs/rust-loop/spec.md`: ADDED "Lock reaping" and "Stray groups"; MODIFIED "Loop pass" (reaping in housekeeping, running locks left busy, `reaped` and `stopped`) and "Pass wake inputs" (reap deadlines).
- `specs/rust-run/spec.md`: ADDED "Reaped lock".

Shared files: `crates/kernel/loop/src/reap.rs` and `crates/kernel/loop/src/reap/**` (task 3 reaps locks, task 4 adds strays).
