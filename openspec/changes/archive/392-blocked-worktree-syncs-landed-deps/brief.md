---
queue_item: blocked-worktree-syncs-landed-deps
queue_hash: sha256:45caea5eeefe5c7aa99e6eaaf4f0f7426a89c55e125b32c6c7a4478e0dd2c0ba
planner: null
date: 2026-11-12
---

### Goal

388 (rust-conflict-reaction) sat blocked "waiting for 387" after 387 landed, and no osq command could move it: the dependency gate waits for a sync that only runs after the gate, `osq sync 388` stopped and pointed at `osq plan 388`, and `osq plan 388` refused because nothing needs steering. A change must never wait on a dependency that has already landed, and every stop must name a command that works. This fixes the TypeScript watcher, which runs osq today; the Rust run already reads landed dependencies from the default branch.

### Context

As of 2026-11-12:

- `isDependencyDone` (`src/core/status/dependency-readiness.ts`), called from `resolveUnmetDependencies` in `src/core/status/state.ts`, finds a dependency done only when `archive/<dep>` exists in the waiting change's own tree. A worktree change's tree is its branch, so a dependency that landed on main after the branch was cut stays unmet.
- The watcher syncs a worktree with the default branch only in `syncBeforeSpawn` (`src/watcher/sync-run.ts`), which runs after the dependency gate. A blocked change is never synced, so it never sees the archive folder.
- 388 is the case: its branch `osq/388-rust-conflict-reaction` was cut at `ca2f0994` (386 landed) with `osq: 388 approved` at 2026-11-11 20:34, two minutes after 387 was approved (`6357c072`, also on `ca2f0994`). Its `.run/stacked-on` names 387 with 387's hash. 387 archived on its branch at 22:08 and landed as `01de17b0` at 00:08. "Stacked cut" (watcher-and-harness) should have waited while 387 was approved and cut from 387's archive commit; it is not known what cut 388 from main instead. Both TS approve (`approveIntoWorktree`) and Rust approve record a stacked approval when a declared dependency is approved.
- `osq sync 388`, with the watcher stopped, stopped with `requirement_changed` (387 also modified rust-core "Rust rebuild decisions") and the message "run osq plan 388 to revise the plan against main". version-control "Sync on request" records only a `sync_stopped` event and writes no marker ("Stop is recorded, not halted"), so `deriveSteering` (`src/core/status/steering.ts`) finds no trigger and `osq plan 388` refuses with "is approved and needs no steering".
- `osq reject 388` refuses too: a blocked change is "approved and healthy".
- `osq status` shows `next: blocked (waiting for 387) — osq show 387` for a landed 387 (`src/core/status/next-step.ts`).
- The Rust run's sync (`crates/features/run/src/feature/sync.rs`, `waits_for_dependency`) reads each `stacked-on` dependency's archive on the default branch.

### Requirements

- A change in an osq worktree whose only unmet dependencies have landed on the default branch is synced by the watcher with the default branch in the same cycle, as "Watcher sync" syncs before a spawn, and a stop halts it as that sync's stops do, so `osq plan <id>` can steer a `requirement_changed` or `sync_conflict` stop. A dependency that has not landed still blocks.
- `osq status` and `osq show` never name a landed dependency as what a change waits for.
- A manual `osq sync` stop names a command that works for that stop; for 388's case that is not a bare `osq plan <id>` that then refuses.
- The plan says why 388 was cut from main while 387 was only approved, and fixes it if it is a bug; a test reproduces the order of events above (387 approved, 388 approved stacked on it, a watcher cycle) and proves 388 is not cut until 387 archives.
- Tests prove the 388 sequence end to end on a fixture: dependency approved, dependent cut early from main, dependency archived and landed, a watcher cycle syncs the dependent, and a requirement change halts it with a trigger `osq plan` accepts.

### Non-goals

- The Rust loop.
- Changing when a change counts as approved, or the stacked approval's format.
- Unsticking 388 by hand; once this lands, the watcher syncs and halts it, and 388 is replanned with `osq plan 388`.
