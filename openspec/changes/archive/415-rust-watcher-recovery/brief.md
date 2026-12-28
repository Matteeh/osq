---
queue_item: rust-watcher-recovery
queue_hash: sha256:55ccf2ae09da028e7f55901eab32f86b96dfd6a57d9e70a2d3d70664e777282e
planner: null
date: 2026-12-28
---

### Goal

A trial of Rust osq on a copy of this project on 2026-12-28 showed three ways the watcher harms its own changes. It stops its own formatter, it exits when a file it wants to remove is already gone, and a crash at the end of a task leaves the change stuck for good without a message.

### Context

- `<task>.format.process.json`, which 405 added, is read in `crates/kernel/loop/src/reap/stray.rs` as the harness record of a task named `1.format`. No lock has that name, so every pass during a format run stops the formatter.
- The run and the clean-up then both remove the record. The one that comes second gets "not found", which ends the pass with an error and the whole watcher with it.
- `crates/features/run/src/feature/done.rs` writes the done marker, then the `done` event, then ticks the checkbox, and the commit follows. After a crash between two of these the task counts as done, so adopting it is refused, while its lock starts a lane every 30 seconds. Without a `done` event the change never archives. A death has the same gaps, and its lock also blocks `osq retry`.
- A lock older than `timeouts.staleLockSeconds` takes another path, the run's reaction to `lock_reaped`, which only removes the lock of an ended task.

### Requirements

- A pass never stops a format run whose own run is alive, and still stops one whose run is gone.
- A process record that is already gone never ends a pass.
- After a crash at any point between a task's marker and the removal of its lock, the next pass finishes what is missing: the event, the checkbox, the commit. Nothing is written or committed twice.
- The same holds when the lock is found only after it went stale.
- A finished change then archives by itself, and never while its last task is still being committed.

### Non-goals

- Changing what adopting a task that has not ended does.
- What osq writes when it archives, which `rust-archive-records` covers.
