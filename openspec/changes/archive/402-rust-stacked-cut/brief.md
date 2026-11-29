---
queue_item: rust-stacked-cut
queue_hash: sha256:6ded3d0806c7b5b55ed6993ddd40dca202f39b21ca86bae300e6d6c5c754632b
planner: null
date: 2026-11-22
---

### Goal

A change approved on top of an unlanded one sits as a stacked approval. TypeScript's watcher cuts it into its own worktree when its dependencies allow ("Stacked cut" in watcher-and-harness, `src/watcher/stack-run.ts`, `src/core/spec/stack-cut.ts`); the Rust loop and run feature leave stacked approvals alone, so they never run.

### Requirements

- Each loop pass decides for every stacked approval, as "Stacked cut" does: wait, halt with `dependency_changed` or `dependency_diverged`, or cut at the default branch or at the first archived dependency's branch.
- A cut change runs as any worktree change does; a failed cut halts with `stack_cut_failed` and keeps the stacked approval.

### Non-goals

- Syncing, messaging or landing stacked changes.
