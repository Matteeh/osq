---
queue_item: rust-state-retry
queue_hash: sha256:df9f984e2a5d8f1d3ef0d74de6428b1ccd934d54ff7cb4fef32a4781a9403c66
planner: null
date: 2026-12-31
---

### Goal

The retry feature reads and writes state through the storage kernel alone.

### Context

Step 1 of ADR 035 section 6: every feature reads and writes state through storage, so that a later change can put a database behind it. 419 (`rust-storage-door`) built the first door, `ChangeState`, and moved the lint feature. On 2026-12-30 it names state files in 16 source files. It clears the markers that a run writes, so it comes after `rust-state-run`.

### Requirements

- Every byte osq writes, and every answer it gives, stays the same.
- The accepted numbers of these crates in `ACCEPTED_STATE_NAMES` go to none, or the plan says which file stays and why.

### Non-goals

- A database, or a new stored format.
