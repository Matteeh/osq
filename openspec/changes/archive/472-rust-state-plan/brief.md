---
queue_item: rust-state-plan
queue_hash: sha256:d96ea3c4e8fdfbc53fa5cf8bd3a114fb9797d0e15e6c49149dfd06389b81280b
planner: null
date: 2026-12-31
---

### Goal

The plan feature reads and writes state through the storage kernel alone.

### Context

Step 1 of ADR 035 section 6: every feature reads and writes state through storage, so that a later change can put a database behind it. 419 (`rust-storage-door`) built the first door, `ChangeState`, and moved the lint feature. On 2026-12-30 plan names state files in 8 source files. Another change to this feature, the talk with the planner, lands first. Some read a file from another branch with git, such as `.run/approved`, so storage has to give the path or the reading of the text.

### Requirements

- Every byte osq writes, and every answer it gives, stays the same.
- The accepted numbers of these crates in `ACCEPTED_STATE_NAMES` go to none, or the plan says which file stays and why.

### Non-goals

- A database, or a new stored format.
