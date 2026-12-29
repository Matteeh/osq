---
planner: null
date: 2026-12-28
---

### Goal

A feature can offer an operation, a call with a JSON answer, next to its commands, and the inbox offers the first one. This is the half of the queue item `rust-server-core` that needs no server, so change 420 can put HTTP in front of it.

### Context

ADR 034 sections 2 and 3 hold the decisions: operations, access that is closed by default, and `run_operation` in the loop kernel.

### Requirements

- The `Feature` trait gains `operations` and `call` with defaults, so no existing feature changes.
- Every operation and command has an access level, and one that names none is `Local`.
- The loop kernel gains `run_operation` next to `run_command`.
- The inbox is the first operation. Reading it changes nothing, not even when the person last looked.

### Non-goals

- The server, its settings and its command: change 420.
- MCP's mark on an operation: `rust-mcp`.
