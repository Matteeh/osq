---
queue_item: rust-workspace-build-settings
queue_hash: sha256:8f1ae36f9dd3db30a233498a4d27fcf5a3f7932de9409d92cd77232fa8553645
planner: null
date: 2026-11-16
---

### Goal

The `target` folder is 49 GB because 425 test binaries each carry full debug info, verify rewrites a stale `Cargo.lock` instead of failing, and the manifest claims a Rust version nothing builds on. Small settings fix each.

### Context

As of 2026-11-11 (Notion: Rust setup review, November 2026, findings 3 and 6):

- The root `Cargo.toml` has no `[profile]` section. `rust-toolchain.toml` pins 1.99.1 while `rust-version` says 1.89. `insta` is a workspace dependency no crate uses, and the report crate has an empty `[dev-dependencies]` table.
- The cargo calls in `scripts/verify-rust.sh` do not pass `--locked`. Land rebuilds a conflicting `Cargo.lock` (262), and a task that changes a manifest changes the lock with it (235).

### Requirements

- `[profile.dev]` sets `debug = "line-tables-only"`, and backtraces in test failures still name file and line.
- Every cargo call in `scripts/verify-rust.sh` and the Rust CI workflow that builds or tests passes `--locked`, and a test proves verify fails on a lock file that does not match the manifests.
- `rust-version` equals the pinned toolchain, with a test that keeps them equal; the unused `insta` entry and the empty table are removed.

### Non-goals

- cargo-nextest; `rust-nextest-verify` adds it.
- Cleaning the existing `target` folder; a human runs `cargo clean` once.
