---
planner: null
date: 2026-12-28
---

### Goal

Only the storage kernel knows that osq's history is read with SQLite. `osq query` keeps working exactly as today, through a storage call.

### Context

ADR 034 lists the rule "only the storage kernel depends on `rusqlite`" and leaves it to `rust-server-core`. Change 420 left it out to stay small, as its brief allows. The report feature is the only other user.

### Requirements

- Storage gives one call that runs a read-only select over a project's history and returns plain values.
- `osq query` prints the same bytes for every select it answers or refuses.
- A gate fails when another crate depends on `rusqlite`.

### Non-goals

- Updating the history instead of rebuilding it: `rust-read-model-updates`.
- Moving the report feature's other reads.
