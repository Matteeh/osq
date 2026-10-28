---
queue_item: rust-loop-runtime-adr
queue_hash: sha256:87afbf03f467ab570b81230eb3cae6379b9fec098a3f55b3d9c4e2da6fdf513e
planner: null
date: 2026-10-27
---

### Goal

The loop pass says what happens; this ADR says how it runs, so the lane, waking and supervision code has one agreed shape, and the sync/async boundary is clear before the server needs it.

### Context

As of 2026-10-26:

- The Loop design brief's "Runtime" and Q6 agreed: synchronous core, kernels and loop with one thread per lane; async only at the server's edge, calling the same command functions through `spawn_blocking`; supervision by process groups, pid records in markers, stall detection and hard caps; the watch service supervises the loop, the loop supervises lanes, and tasks outlive a loop restart; the `notify` crate wakes the loop and a poll every 30 s (from config) catches anything missed; timers wake exactly.
- `notify` is a new workspace dependency, which the ADR must name. ADR 012 governs the TypeScript watch service.
- 352 (stray process report) reads recorded pids from markers; the Rust watcher is to reap strays.

### Requirements

- `decisions/032-rust-loop-runtime.md` records the threading model, the sync/async boundary and when to revisit it, supervision and restart, waking by `notify` plus the configured poll, and what the loop reaps.
- It says which parts of ADR 012 carry over to a Rust watch service and which it replaces.
- It names its enforcement, such as a lint gate that no kernel or feature crate depends on an async runtime.

### Non-goals

- Building the loop or the watch service.
- The server's own runtime beyond the boundary.
