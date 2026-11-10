---
queue_item: rust-loop-reap
queue_hash: sha256:bc3c39dff64225cba6c1155ac68de426605896635bad5d901bfca7b3c031cad9
planner: null
date: 2026-11-05
---

### Goal

ADR 032 section 5: reaping is housekeeping in each pass, and the loop reaps only what its records name: a running lock whose process is gone or past the stale limit, a change lock whose holder is gone, and a recorded process group whose task or verify is done, dead or gone from the queue. Anything else that looks stray is only reported, as doctor does.

### Context

As of 2026-11-02:

- 352 gave doctor and the inbox a stray report (`crates/kernel/harnesses/src/strays.rs`, `find_strays`, `stray_check`); strays count only after `staleLockSeconds`.
- rust-loop-supervise records the process group and start time for each started process.
- The change lock records its holder with pid and since (366).
- The TypeScript watcher reaps stale running locks and then auto-retries.

### Requirements

- A housekeeping step removes a running lock or change lock whose recorded process is gone, or a running lock older than `staleLockSeconds`, and appends an event naming it.
- It kills a recorded process group whose task or verify is done, dead or no longer in the queue, through the supervise kill, and appends an event naming the group.
- It never kills a process without a record; unrecorded strays stay in doctor's report.
- Tests use the fake proc root and fixture `.run/` trees for each case, plus one that proves an unrecorded stray survives.
- ADR 032's `checks` gains those tests.

### Non-goals

- Auto-retry after a reaped lock; that is retry's reaction.
