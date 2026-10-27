---
queue_item: rust-run-sync-before-spawn
queue_hash: sha256:88ca085f5e5adf91740a3475942b8ba8d42267c4e8f061c5805a2795f288b245
planner: null
date: 2026-10-26
---

### Goal

Rust `osq run` starts a task on a branch that may be hours behind the default branch, so the executor works on stale code and a conflict shows up only at land. It syncs first, as the TypeScript watcher does, through the sync kernel.

### Context

As of 2026-10-26:

- watcher-and-harness "Watcher sync": before a task spawns, after the worktree check and before the scope audit, when no task has a done marker or the next task's attempt is above 1, the watcher runs the sync; a stop halts the change with `requirement_changed`, `sync_conflict`, `sync_verify_red` or `sync_failed`, and stacked dependents that wait on their dependency skip it.
- The sync kernel (`osq-kernel-sync`, 345) offers `sync_change` with `SyncOptions` and returns a typed outcome or `SyncStop` with conflicted paths. Land and approve call it; the run feature (`crates/features/run`) does not depend on it yet.
- Rust run already has worktree checks and halts (rust-run "Worktree checks", "Worktree halt").

### Requirements

- Rust `osq run` on a change in its worktree syncs at the same point and under the same conditions as "Watcher sync", and halts the change with the stop's reason and message as "Worktree halt" says.
- After a sync that merged, run reads the change again before it picks the task.
- A stacked dependent waiting on its dependency is not synced.
- Tests use scratch repositories and cover a first task after main moved, a retried attempt, a conflict that halts, and a later first-attempt task that does not sync.

### Non-goals

- Syncing before archive; `rust-archive-sync-before-archive` does that.
- The trial merge each pass.
- TypeScript's watcher.
