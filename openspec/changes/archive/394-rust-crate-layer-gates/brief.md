---
queue_item: rust-crate-layer-gates
queue_hash: sha256:2af4d5e4c101c8631ae970ce6419b752b25c8c6af63e7375c15654bf831e3b31
planner: null
date: 2026-11-16
---

### Goal

Two rules the Rust ADRs promise a gate for hold only by habit. Cargo accepts a feature that depends on a feature, and a crate without `[lints] workspace = true` escapes every lint silently. With the loop landing changes by itself, both need a gate.

### Context

As of 2026-11-11 (Notion: Rust setup review, November 2026, finding 1):

- ADR 022: a crate depends only on layers below it, `apps`, `features`, `kernel`, `core`; a feature never depends on a feature, and `core` on nothing in the workspace. Only `crates/kernel/loop/tests/loop_dependencies.rs` checks any of it, for the loop alone.
- ADR 023: every crate inherits the workspace lints and loosens none.
- The linter kernel already reads the workspace for its corpus gates, such as the async runtime gate (374).

### Requirements

- A rust-linter gate reads every workspace member's manifest and gives one finding for each dependency on a crate of the same or a higher layer, a kernel crate depending on a kernel crate being allowed, and one for each crate whose manifest lacks `[lints] workspace = true`.
- A corpus test runs it on this workspace and passes; fast tests run it on fixture manifests for each finding.
- ADRs 022 and 023 name the tests in their checks.

### Non-goals

- The one-public-item rule for feature crates.
- cargo-deny.
