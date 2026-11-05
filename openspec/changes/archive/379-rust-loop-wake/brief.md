---
queue_item: rust-loop-wake
queue_hash: sha256:8af15e4676c5a1c54392a52bfd1675d4b7d727d4ce5033f9550e3aaa55609b7b
planner: null
date: 2026-11-04
---

### Goal

ADR 032 section 4: the loop wakes on `notify` file events, a poll from config (30 seconds by default) for what events miss, and exact timer deadlines such as a pause's end or a retry's backoff. A wake signal carries no data, and wakes during a pass coalesce into one more pass.

### Context

As of 2026-11-02:

- The TypeScript watcher uses chokidar and a one-second `setInterval`; ADR 032 replaces both for group `rust`.
- `notify` is not yet a workspace dependency. ADR 032 makes it one, used only by the loop kernel, so this item adds it to the root `Cargo.toml`'s `[workspace.dependencies]`.
- The pass from rust-loop-pass-skeleton runs once when called; nothing repeats it.
- ADR 032 says an empty pass costs one ref read per change and one size check per event file.

### Requirements

- The loop watches `openspec/` and each running change's worktree `.run/`, and updates the watched set as changes start and finish.
- The poll interval is a config key, 30 seconds by default, read by the config kernel.
- The loop sleeps until the earliest of a file event, the poll and the next deadline the pass reports, then runs a pass; wakes during a pass give exactly one more pass.
- Tests drive the wait with a fake clock and fake event source, and one test proves a real file write wakes the loop well before the poll.
- ADR 032's `checks` gains those tests, and a test proves only the loop kernel depends on `notify`.

### Non-goals

- Making an empty pass cheaper than it is; measure first.
- The watch service.
