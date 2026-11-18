---
queue_item: rust-scope-files-in-specs
queue_hash: sha256:13a7281f695f219e6df897d7f280ac2fe7c2460aa14009d97140f20271cec156
planner: null
date: 2026-11-17
---

### Goal

The `lint`, `show`, `run` and `archive` features depend on the loop kernel only for `scope_files`. That one import pulls `notify` and the harnesses kernel into each of them, and rebuilds them whenever the loop changes, while the loop is the crate under most work. `scope_files` resolves scope entries with the specs kernel's `scope_covers_path`, so it belongs next to it.

### Context

As of 2026-11-17 (Notion: Rust setup review, November 2026, finding 4):

- `scope_files` lives in `crates/kernel/loop/src/scope.rs` with `scope/files.rs`, under rust-loop's "Scope files" requirement, and is tested by `crates/kernel/loop/tests/scope_files.rs` on `crates/kernel/loop/tests/fixtures/repo/`.
- The loop kernel itself calls it in `active.rs`. The four features' sources import nothing else from the loop kernel; archive's tests still use the loop kernel.
- ADR 027 lists the loop's `scope_files.rs` test as enforcement, rust-core's ADR rows name the loop kernel's scope tests, and rust-archive's spec text names "rust-loop `scope_files`".
- The specs kernel's "Public API" requirement lists every item it exports.

### Requirements

- `scope_files` is exported by the specs kernel with the behaviour and table rust-loop's "Scope files" requirement has today, and that requirement moves to rust-specs.
- The loop kernel and the four features call it there; `lint`, `show` and `run` no longer depend on the loop kernel, and `archive` keeps it only where its tests need it.
- Every spec, ADR and test that names the old place names the new one.

### Non-goals

- Changing what `scope_files` returns.
- Moving `append_line` out of the storage kernel.
