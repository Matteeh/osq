---
queue_item: rust-async-runtime-gate
queue_hash: sha256:f2cdf9248aa4ff0b958a75ad7026ae90e7f9ce6572411e0514d7b350a764ef47
planner: null
date: 2026-11-03
---

### Goal

ADR 032 keeps core, every kernel, every feature and the loop synchronous, with async only at the server's edge. Nothing checks it yet, so one dependency added for convenience would bring a runtime into every crate and test. A linter gate makes the rule fail fast.

### Context

As of 2026-11-02:

- ADR 032 section 1 names `tokio`, `async-std` and `smol`; its Enforcement lists this item.
- The linter kernel (`crates/kernel/linter`) already scans the workspace (`workspace.rs`: `workspace_members`, `workspace_node_spawns`, `workspace_mutant_skips`) and runs the link gates in `gates/`.
- No crate depends on an async runtime today; `crates/apps/` holds only `cli`.

### Requirements

- A linter kernel function reads the workspace's `Cargo.lock` and each member's manifest and names every core, kernel or feature crate that depends on an async runtime, directly or through any dependency in `Cargo.lock`.
- The runtimes come from one list in the linter, and a dependency counts whatever its version or features.
- `sh scripts/verify-rust.sh` fails with the crate and the path to the runtime when the gate finds one; app crates are allowed.
- ADR 032's `checks` gains the gate's test.
- Tests cover a direct dependency, one through another crate, an app crate that is allowed, and today's clean workspace.

### Non-goals

- Banning `async fn` in source; the dependency gate is enough while no runtime is reachable.
- The server app.
