---
planner: null
date: 2026-12-28
---

### Goal

The loop kernel can tell a reader outside the loop which changes the files of a moment ago belong to. It is the half of `rust-server-events` that needs no server: 420 has to land before `/api/events` can be planned on top of it.

### Context

ADR 034 section 8. The behaviour is web-inspection "Server-sent invalidation" and "Invalidation across worktrees". ADR 032 allows `notify` in the loop kernel only.

### Requirements

- One piece of news holds the sorted ids of the changes whose files changed, and none when anything may have changed.
- Several file changes inside a short time give one piece of news.
- Changes in osq's worktrees and stacked approvals count, and so does one that is approved after the start.
- It can be stopped from another thread, which ends its watches.
- A test proves that a change on disk gives news.

### Non-goals

- The server and its setting `serve.eventDebounceMs`.
- What wakes the loop.
