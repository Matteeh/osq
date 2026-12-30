---
queue_item: rust-server-start
queue_hash: sha256:592f706058c00c29f5ae0cfb268417bb0136c8d643b14888887abc3a397a0ce3
planner: null
date: 2026-12-30
---

### Goal

The always-on server for a person's phone and other machines is the Rust one.

### Context

ADR 014 and ADR 012. `osq server start` and `stop` run the TypeScript server on a clone of its own today; the code is `server.ts` and `server-worker.ts` in `src/cli/`. Only such a server pushes a land to `origin`, before it moves its own default branch.

### Requirements

- `osq server start`, `stop` and their status run the Rust server on its clone, in the background, and it restarts on a new build and never while a command runs.
- A land there publishes to `origin` first, as in TypeScript.
- It answers forwarded commands and `/api/server`, which the dashboard asks for only there.

### Non-goals

- Deleting the TypeScript server.
