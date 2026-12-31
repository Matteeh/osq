---
queue_item: rust-state-run
queue_hash: sha256:697029cc300d53f49b523be6754d0274ae2631782d3e672ab5c36b01d950199d
planner: null
date: 2026-12-31
---

### Goal

The run feature and the harnesses reach markers, events, logs and results through the storage kernel alone.

### Context

Step 1 of ADR 035 section 6: every feature reads and writes state through storage, so that a later change can put a database behind it. 419 (`rust-storage-door`) built the first door, `ChangeState`, and moved the lint feature. The run feature is the largest: 28 source files on 2026-12-30, and harnesses has 1. It writes a marker and its event in two steps in several places, where the door has one call for both.

### Requirements

- Every byte osq writes, and every answer it gives, stays the same.
- The accepted numbers of these crates in `ACCEPTED_STATE_NAMES` go to none, or the plan says which file stays and why.
- A crash at any point between two writes ends as it does today.

### Non-goals

- A database, or a new stored format.
