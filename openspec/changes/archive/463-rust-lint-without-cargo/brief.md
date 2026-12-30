---
queue_item: rust-lint-without-cargo
queue_hash: sha256:b48223d4529bf3a399f0d80043ceb6aec5c00459bd38154d797248b8924cd97e
planner: null
date: 2026-12-30
---

### Goal

`osq lint` works in a project that has no `Cargo.toml`.

### Context

In a project with only TypeScript it stops with `lint failed: <root>/Cargo.toml: No such file`. Osq must work for any project (ADR 017). Found on 2026-12-31.

### Requirements

- A project without a root `Cargo.toml` is linted, and its findings are those that do not need Rust.
- A `Cargo.toml` that is there and cannot be read is still an error.
- The test "spawns the second change while the first lane runs" in `tests/watcher-parallel-changes.test.ts` waits long enough for a busy machine. It has ten seconds today and killed change 461.
