---
queue_item: rust-state-loop
queue_hash: sha256:8b29e221b90b9c6aadb36ec4eb6103bb6fa7a7f8125e973efc58f3d9c3f6e38c
planner: null
date: 2026-12-31
---

### Goal

No crate outside the storage kernel names a file of osq's state.

### Context

Step 1 of ADR 035 section 6: every feature reads and writes state through storage, so that a later change can put a database behind it. 419 (`rust-storage-door`) built the first door, `ChangeState`, and moved the lint feature. What is left then is the archive feature with 7 source files, the loop with 8, sync with 7 and core with 1, as counted on 2026-12-30. The linter names state because it looks for it.

### Requirements

- Every byte osq writes, and every answer it gives, stays the same.
- The accepted numbers of these crates in `ACCEPTED_STATE_NAMES` go to none, or the plan says which file stays and why.
- `ACCEPTED_STATE_NAMES` holds only the linter.

### Non-goals

- A database, or a new stored format.
