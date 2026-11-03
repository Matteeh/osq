---
queue_item: rust-reject-stacked
queue_hash: sha256:244c3db12ddb6d9e44becd6b1989ade16f62c31c21bed097b89bae435f3fae30
planner: null
date: 2026-11-03
---

### Goal

Rust approve can stack a change on the approved changes it overlaps (342), but Rust reject looks only in the checkout and worktrees and skips stacked approvals. Rejecting a stacked change works in Rust as in TypeScript.

### Context

As of 2026-10-26:

- `crates/features/approve/src/reject.rs` lists "the project root's trees, with its worktrees and no stacked approvals".
- TypeScript reject withdraws a stacked approval and prints `  Withdrew stacked approval: <path>` (`src/cli/reject.ts`).
- 342: a stacked approval is a `.stacked` copy of the change folder plus its `stacked-on` record, with no branch.

### Requirements

- Rust `osq reject <id>` finds a stacked approval, withdraws it as TypeScript does, writes the same files, markers and events, and prints the same lines.
- Tests compare with TypeScript's `dist` on scratch repositories.

### Non-goals

- Running stacked changes.
- Sync and message for stacked changes.
