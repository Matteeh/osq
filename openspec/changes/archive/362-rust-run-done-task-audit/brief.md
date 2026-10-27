---
queue_item: rust-run-done-task-audit
queue_hash: sha256:5c2d866ec59cff455cf04e313b5ceb9b2e5e8666b2a17292a17021cfa8d19679
planner: null
date: 2026-10-26
---

### Goal

Before a task spawns, osq checks that no done task's files changed without a known writer. TypeScript has two paths for this that stepped on each other in 326. Rust builds one gate, as the Loop design brief's Q7 decided.

### Context

As of 2026-10-26:

- TypeScript: `src/watcher/regression.ts` (scope audit of done tasks, `regressed` on a change) and `src/watcher/auto-recertify.ts` (a later task sharing a file recertifies the earlier one), plus the sync's own recertification. The `recertifications` table (`osq query`) records each one with `credited_to` and `source`.
- Loop design brief Q7: one check labels every changed file of a done task by its writer: a later task that shares the file, a sync, or a human manual edit (`openspec/manual/` records, 338). If every file has a known writer and the verify passes, it refreshes the fingerprint once. It halts only on a file with no known writer, or on a red verify.
- Rust run has the task's own scope audit (`crates/features/run/src/feature/scope.rs`, `osq_core::scope::audit_scope`) but no check of done tasks.

### Requirements

- Rust `osq run` runs the gate before a spawn and labels each changed file of each done task with its writer.
- All known writers and a green verify: one recertification per task, recorded as TypeScript records it, so the `recertifications` table reads it.
- An unknown writer or a red verify halts the change, naming the file and the task.
- Tests cover each writer, an unknown writer, a red verify, and a clean tree that does nothing.

### Non-goals

- Fixing TypeScript's two paths.
- The archive's own checks.
