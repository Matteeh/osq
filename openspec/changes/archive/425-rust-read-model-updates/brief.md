---
planner: null
date: 2026-12-28
---

### Goal

A page that shows history costs one query. Today every history query rebuilds the whole read model first.

### Context

A rebuild took 1.3 to 2.3 seconds for 399 archived changes on 2026-12-23, and grows with every change. ADR 034 section 4 says the server rebuilds once at start and then updates only the changes the watcher names. `build_read_model` is in `crates/kernel/storage/src/model/`.

### Requirements

- Storage can update the read model for a given list of changes in one transaction, a change that was removed or archived included.
- A property test over sequences of changes proves that an updated model equals a rebuilt one.
- The read model can still be deleted at any time and is then rebuilt.
- A model written by another version of its tables is rebuilt, never updated.
- The plan measures an update on this repository's archive and records the time.

### Non-goals

- Making the database the truth. `rust-database-adr` decides that.
- Changing what `osq query` returns.
