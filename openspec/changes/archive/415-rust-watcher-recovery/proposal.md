---
title: The Rust watcher survives its own clean-up and a crash at any point of a task's end
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-harnesses, rust-storage, rust-vcs]
---
## Goal

A trial of Rust osq on a copy of this project, on 2026-12-28, showed the
watcher harming its own changes in three ways:

1. It stops its own formatter. The clean-up reads the formatter's process
   record as one left behind by a crash.
2. It exits when a file it wants to remove is already gone, which happens right
   after the first problem.
3. A crash at the end of a task leaves the change stuck for good. The task
   counts as done, so nothing finishes it, and the change never archives. No
   message says so.

After this change the clean-up knows a formatter's record and never fails on a
missing one. After a crash the next pass writes what the ended task still
lacks: its event, its checkbox and its commit. The change then goes on or
archives by itself.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

## Non-goals

- Adopting a task that has not ended works as before.
- The missing `archived` event and the bookkeeping files osq commits, which `rust-archive-records` covers.
- The TypeScript osq, which the switch replaces.

## Surface

None

## Decisions

- ADR 022: the clean-up stays in the loop kernel and the recovery in the run feature; no feature calls another.
- ADR 023: the recovery is one small private module, `ended.rs`, that both callers use.
- ADR 024: each new test names its `Covers:`.
- ADR 025: no stored format changes; the events are the ones a run writes today.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: no command or feature is added.
- ADR 029: no config key is added.
- ADR 030: the reaped lock reaction stays safe to deliver again, and the archive reaction fails without a record while a run still holds the change.
- ADR 031: an archive still starts from the last task's `done` event.
- ADR 032: section 3's adoption now also covers a task whose run stopped after its marker.
- ADR 033: unchanged.
- ADR 034: no server work.
- ADR 035: no state is stored elsewhere.

## Assumptions

- A done marker is trusted after a crash, so verify does not run again for the task. The archive verifies every task anyway.
- When the archive's turn comes while the last task is still being committed, the watch log gets one line saying that it waits. That is rare and harmless.
- A process record that cannot be removed stays without a message. The next pass tries again.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-loop/spec.md`: MODIFIED "Stray groups" (format records, removals that never fail). Every scenario is kept and two are added.
- `specs/rust-run/spec.md`: ADDED "Ended task recovery"; MODIFIED "Task adoption", "Run refusals" and "Reaped lock" to lead to it. One table row of "Reaped lock reaction" changes.
- `specs/rust-archive/spec.md`: MODIFIED "Done reaction" (waits for a running lock). One scenario is added.
- `specs/rust-cli/spec.md`: ADDED "Crash recovery through the loop".

The tasks share no file. Task 3 follows task 2 because its end-to-end test needs the recovery.

On 2026-12-28 all of this was built in a throwaway clone. The workspace's loop,
run and archive tests passed except the two in `run_reaped.rs` that task 2 may
change, the end-to-end test failed without the fix and passed with it, and
cargo-mutants missed none of 40 mutants.
