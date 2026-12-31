---
queue_item: rust-state-plan-land
queue_hash: sha256:4bd383e6aedbd3c39349927ed28806e242cd3d2f24e15b85079cdb9b49a7a1ee
planner: null
date: 2026-12-30
---

### Goal

The land feature and the vcs kernel read and write state through the storage kernel alone.

### Context

Step 1 of ADR 035 section 6: every feature reads and writes state through storage, so that a later change can put a database behind it. 419 (`rust-storage-door`) built the first door, `ChangeState`, and moved the lint feature. On 2026-12-30 land names state files in 4 source files and vcs in 1. Some read a file from another branch with git, such as `.run/approved`, so storage has to give the path or the reading of the text.

### Requirements

- Every byte osq writes, and every answer it gives, stays the same.
- The accepted numbers of these crates in `ACCEPTED_STATE_NAMES` go to none, or the plan says which file stays and why.

### Non-goals

- A database, or a new stored format.
