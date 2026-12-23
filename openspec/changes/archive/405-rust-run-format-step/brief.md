---
queue_item: rust-run-format-step
queue_hash: sha256:2f5c74d4d4fd9221edd642f670d5b18e1f9098636cf0d19c151888c25166542a
planner: null
date: 2026-11-29
---

### Goal

TypeScript's `gates.formatCommand` formats a task's changed scoped files before its verify; Rust has no format step, and `osq.toml` lists the setting as unread. In TypeScript one formatter got every file, and biome once rewrote copied Rust goldens and broke 305's byte-exact tests.

### Requirements

- Rust config reads a format command per language, and the run feature runs each on the task's changed scoped files of that language, through the languages adapter (ADR 017), before verify.
- A file no configured formatter's language owns is left alone, and each tool's own ignore config holds.
- osq's `osq.toml` sets `cargo fmt` for Rust and biome for TypeScript.

### Non-goals

- Formatting files outside the task's scope.
