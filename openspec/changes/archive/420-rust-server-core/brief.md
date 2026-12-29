---
queue_item: rust-server-core
queue_hash: sha256:ae6a0001fe30786e0c253045633137ba5f373d684aecf59b16d186e45fe3f95d
planner: null
date: 2026-12-28
---

### Goal

The Rust server exists and answers its first requests, with the layers ADR 034 decides in place and checked. Every later server item adds to it without changing its shape.

### Context

ADR 034 sections 1, 2, 3, 5 and 12 hold the decisions. `crates/apps/server` does not exist yet. The report feature depends on `rusqlite` itself today, for `osq query`.

### Requirements

- `crates/apps/server` is a library with `http/` and `dispatch/`. The CLI app passes it the feature registry, and `osq` stays the only program.
- The `Feature` trait gains `operations` and `call` with defaults, so no existing feature changes. The loop kernel gains `run_operation` next to `run_command`.
- Every operation and command has an access level, and one that names none is `Local`. Dispatch refuses what the caller may not use.
- `osq serve` binds only loopback and refuses a request whose host is neither loopback nor in `serve.allowedHosts`. Paths work under `/p/<project>/` and, for local use, without it.
- One read-only operation of an existing feature is served from end to end. The plan picks it.
- Linter gates enforce the rules ADR 034 lists for `rust-server-core`, including that only the storage kernel depends on `rusqlite`.
- Commands that do not serve start no async runtime.

### Non-goals

- Writes, live updates, MCP and the dashboard's files. Each has its own item.
- Splitting this item is fine: the plan may leave the `rusqlite` move to a change of its own.
