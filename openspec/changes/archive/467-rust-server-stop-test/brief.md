---
queue_item: rust-server-stop-test
queue_hash: sha256:39091f04a96a47ad60020d0e9aef1598fe0dbe31f47562b14bc270f3ec63da90
planner: null
date: 2026-12-30
---

### Goal

The test `server_stops` of `crates/features/watch` passes while other checks run.

### Context

Its stand-in runs 1.2 seconds and must outlive a stop that waits 1 second. On 2026-12-30 it ended first and killed an attempt of 457 and one of 463.

### Requirements

- The stand-in outlives the stop's wait by at least three seconds, and still ends by itself.

### Non-goals

- What `osq server stop` does.
