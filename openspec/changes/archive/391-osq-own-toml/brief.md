---
queue_item: osq-own-toml
queue_hash: sha256:62c83c38126ba70d1f395b1095903c6384e8503f28cb2bacc78dbf04d4f683b7
planner: null
date: 2026-11-11
---

### Goal

Rust osq reads `osq.toml` (ADR 025, ADR 029), and osq's own repository has none, so every Rust command here runs on defaults: other timeouts, limits, banned words and gates than the TypeScript watcher uses. The switch needs the file, and writing it now shows which settings Rust still cannot read.

### Context

As of 2026-11-11:

- `osq.config.ts` at the root is what TypeScript reads. ADR 025 says `osq.toml` is written by hand, once.
- rust-config reads timeouts, concurrency, vcs, roles, pi, lint limits, banned words, gates, planning, harnesses, traceability, land and watch; unknown keys are errors.
- The server clone and CI check out the same files.

### Requirements

- A committed `osq.toml` at the root holds every setting of `osq.config.ts` that rust-config reads, with the same value.
- A test fails when the two files disagree on a setting both read, so they cannot drift before the switch.
- Each setting of `osq.config.ts` that rust-config cannot read yet is listed in the file as a note, and in the plan's result as a candidate queue item; none is added to rust-config here.
- `osq-rs doctor` and `osq-rs status` run on the repository with the file in place.

### Non-goals

- Deleting `osq.config.ts`.
- New rust-config keys.
