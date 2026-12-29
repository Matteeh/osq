---
planner: null
date: 2026-12-28
---

### Goal

Rust osq removes a worktree that holds a big build folder. Today `osq reject` stops git after 10 seconds, the limit for a quick read, and leaves the worktree behind.

### Requirements

- `osq.toml` reads `timeouts.gitWorktreeRemoveSeconds`, with TypeScript's default of 1800.
- `git worktree remove` is bounded by it, and every other git command keeps its limit.

### Non-goals

- Deleting worktrees that older runs left behind.
