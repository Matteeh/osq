---
queue_item: rust-state-show
queue_hash: sha256:65671d4654a6d337c16623f6f3f2b4363b5ca5011484904911a03c11a38c029e
planner: null
date: 2026-12-30
---

### Goal

`show`, `status`, `inbox` and the dashboard read what osq recorded about a change through the storage kernel alone.

### Context

Step 1 of ADR 035 section 6: every feature reads and writes state through storage, so that a later change can put a database behind it. 419 (`rust-storage-door`) built the first door, `ChangeState`, and moved the lint feature. On 2026-12-30 the show feature names state files in 9 source files, inbox in 1 and capability in 1. These reads feed the dashboard, so they are the ones a database makes fast.

### Requirements

- Every byte osq writes, and every answer it gives, stays the same.
- The accepted numbers of these crates in `ACCEPTED_STATE_NAMES` go to none, or the plan says which file stays and why.

### Non-goals

- A database, or a new stored format.
