---
queue_item: rust-stacked-land
queue_hash: sha256:f80eed2cb52939d980bb006823312b9c4f3b5df45e4ebf6e98fbc2cbd393047f
planner: null
date: 2026-11-22
---

### Goal

Rust `land`, `sync` and `message` refuse a change with a base ("Rust land does not land stacked changes yet", in the land feature's checks). TypeScript lands stacks with a bridge commit (165, `src/core/vcs/sync-bridge.ts`).

### Requirements

- `osq land`, `osq sync` and `osq message` work on a change stacked on another, with the bridge commit TypeScript makes, and the land schedule lands a stack in order.
- The three refusals are removed.

### Non-goals

- Cutting stacked approvals.
