---
queue_item: rust-loop-recreate-worktrees
queue_hash: sha256:b1191d22a507144a90bc58ede560335665076a7c8a2e4cf9c00bf8dcfd8dbc21
planner: null
date: 2026-11-11
---

### Goal

A change's worktree can go missing: a cleaned `~/.osq`, a restored backup, a new machine with the same clone. TypeScript rebuilds it from the change's branch when the watcher starts. The Rust loop lists such a change and then fails every pass on it.

### Context

As of 2026-11-11:

- TypeScript's `recreateWorktrees` in `src/core/vcs/worktree-recreate.ts` prunes stale worktree records once, then adds a worktree for every `osq/` branch whose folder is missing and whose tip still holds the change's approval seal, and gives one line per branch.
- ADR 031 puts keeping osq's state healthy in housekeeping, step 1 of a pass. The Rust vcs kernel lists worktrees (263) and approve creates them.

### Requirements

- In housekeeping, the Rust loop rebuilds the worktree of each `osq/` branch whose folder is missing and whose tip holds its approval seal, at the path approve would give it, and reports each in the pass report so `osq watch` logs it.
- A branch without a valid seal, and a failure for one branch, are reported and stop nothing else.
- With git off it does nothing, and a pass with nothing missing runs no git command beyond the listing it already makes.
- Tests remove a worktree folder under a real repository and run a pass.

### Non-goals

- Rebuilding a branch that was deleted.
- Worktrees of archived changes.
