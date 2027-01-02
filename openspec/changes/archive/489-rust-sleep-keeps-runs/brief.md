---
queue_item: rust-sleep-keeps-runs
queue_hash: sha256:191c7352d73df8feeb6b3361923f441b0aa3e2dc14ae0aee02cbafbe5d991632
planner: null
date: 2027-01-02
---

### Goal

A task that osq itself is running goes on after the computer slept, however long.

### Context

On 2026-12-31 the computer slept during the final check of task 3 of 485. On waking, osq compared the start time of the run with the clock, found it older than the stale limit of 45 minutes, and killed a healthy run. The run has its own time limits, which stand still while the computer sleeps, so the stale limit is not needed for it.

### Requirements

- A run held by a live lane of the same watcher is never cleaned up as stale.
- A lock of another or a gone process is cleaned up as before.
- The watcher does not wake up in a loop for the old limit of such a run.

### Non-goals

- A task started by hand with `osq run` while a watcher looks on.
