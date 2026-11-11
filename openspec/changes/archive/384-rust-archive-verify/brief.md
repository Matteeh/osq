---
queue_item: rust-archive-verify
queue_hash: sha256:692b6f6009498f51d9708ef5f43304d3fa5ecd61e5be882162956b33ee493181
planner: null
date: 2026-11-10
---

### Goal

Rust `osq archive` archives any approved change whose tasks are all done, without running anything. TypeScript's watcher verifies the final tree first, so a change that went red after its last task never reaches the archive. The Rust loop needs the same gate before it may archive by itself.

### Context

As of 2026-11-11:

- TypeScript's `src/watcher/archive-verify.ts` and `archiver.ts` run every task's verify and the proposal's verify on the final tree, then the proposal's `check:` command (125), and stop the change as regressed when one fails or names a missing path.
- Rust's archive (rust-archive "Archive gates") checks the approval seal and the done markers only. It already syncs with the default branch first (361).
- Rust runs a command with rust-harnesses `run_verify`, as the run feature and land's after-land command do, with the verify role's environment (ADR 007).

### Requirements

- Before it writes anything, Rust `osq archive` runs each task's verify, the proposal's verify and the proposal's `check:`, with TypeScript's order, logs, events and markers.
- A red or timed-out command, or a verify that names a missing path, stops the archive as TypeScript does and leaves the change as it was.
- Tests use a fixture change with a local `node verify.cjs` verifier, and cover green, a red task verify, a red change verify, a red check and a missing path.

### Non-goals

- The validator gate at archive or land.
- The mutation check; `scripts/verify-rust.sh` already runs it.
