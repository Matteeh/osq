---
queue_item: rust-state-approve
queue_hash: sha256:a5d2dcf181b27d3534f45f5a6968827598980e1a0c3065c02465f34c9bf01bcc
planner: null
date: 2026-12-31
---

### Goal

The approve feature reads and writes state through the storage kernel alone.

### Context

Step 1 of ADR 035 section 6: every feature reads and writes state through storage, so that a later change can put a database behind it. 419 (`rust-storage-door`) built the first door, `ChangeState`, and moved the lint feature. On 2026-12-30 it names state files in 17 source files.

### Requirements

- Every byte osq writes, and every answer it gives, stays the same.
- The accepted numbers of these crates in `ACCEPTED_STATE_NAMES` go to none, or the plan says which file stays and why.
- The approval hash of a plan does not change.

### Non-goals

- A database, or a new stored format.
