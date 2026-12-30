---
queue_item: rust-server-events
queue_hash: sha256:fa447ff41552e3770c987675cfdadf713953427bb27e9a5a40f51db7053619d5
planner: null
date: 2026-12-30
---

### Goal

An open dashboard shows a change within moments of it happening, without a reload.

### Context

ADR 034 section 8: `/api/events` says that something changed, not what. The contract is web-inspection "Server-sent invalidation" and "Invalidation across worktrees". The loop kernel already holds the only file watcher ADR 032 allows.

### Requirements

- `/api/events` sends `changed` with the sorted ids of the affected changes, and an empty list when anything may have changed.
- Several file changes inside `serve.eventDebounceMs` give one event.
- Changes in osq's worktrees and stacked approvals count, and so does one that is approved while the server runs.
- Stopping the server ends the watcher and every open connection.
- A test proves that a change on disk reaches a connected client.

### Non-goals

- Sending state in the event.
- WebSockets.
