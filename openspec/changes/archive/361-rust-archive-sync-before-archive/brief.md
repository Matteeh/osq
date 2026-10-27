---
queue_item: rust-archive-sync-before-archive
queue_hash: sha256:5847fc42a333a59a1cc9fcf681a08a3786b655da60849881a0403ee49f16ce09
planner: null
date: 2026-10-26
---

### Goal

A change archived on a stale branch merges its spec deltas over living specs that main has since changed, and the conflict surfaces at land. Rust archive syncs first, as the TypeScript watcher does.

### Context

As of 2026-10-26:

- watcher-and-harness "Watcher sync": before it archives, after the worktree check and before the spec check, the watcher runs the sync; a stop halts the change and nothing is archived that cycle.
- `crates/features/archive` archives a worktree change (rust-archive "Worktree archive") and does not depend on `osq-kernel-sync` yet.

### Requirements

- Rust `osq archive` on a change in its worktree syncs before its gates write anything, and a stop halts the change with the stop's reason and message, archiving nothing.
- A sync that merged is followed by the archive reading the change again.
- Checkout changes with git off archive as today.
- Tests use scratch repositories: main moved with no conflict, a conflict that halts, and a requirement main rewrote.

### Non-goals

- Syncing before a task; `rust-run-sync-before-spawn` does that.
- TypeScript's watcher.
