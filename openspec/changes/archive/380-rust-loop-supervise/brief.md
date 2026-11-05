---
queue_item: rust-loop-supervise
queue_hash: sha256:44603885daaa2c7de821f3222349b2f44d842d785f48082896ad4611fa7f9fc9
planner: null
date: 2026-11-04
---

### Goal

ADR 032 section 3: a task and its verify outlive a loop restart. Every process the loop starts is recorded with its pid and start time; a new loop adopts each live one and reads its result from files. A task whose output and events stop growing is killed as stalled, every run has a hard cap, and a kill sends `TERM` to the process group, then `KILL` after a grace.

### Context

As of 2026-11-02:

- The run feature writes `.run/running/<task>.pid` as `{"pid":…,"startedAt":…}` (`crates/features/run/src/feature/lock.rs`); it has no process group or process start time, so a reused pid cannot be told apart.
- 364 runs git in its own process group and kills it with `kill -KILL -- -pid`; the harnesses kernel's `run_verify` uses a process group too (268).
- The harnesses kernel reads a `/proc`-shaped process table (`strays.rs`, `read_processes`), which tests drive with a fake proc root.
- The task timeout already comes from config (311); stall time and kill grace do not exist yet.

### Requirements

- The running record also holds the process group and the process start time, and a record whose pid now names another process counts as gone.
- On start, the loop adopts each recorded live task or verify, watches it through a pidfd where the OS has one or the poll otherwise, and finishes it from files as for its own child.
- Stall time and kill grace are config keys; the stall check uses the growth of the task's output and event files.
- A stall or hard-cap kill sends `TERM` to the group, then `KILL` after the grace, and appends an event naming the reason.
- Tests use the fake proc root and short sleeps that end on their own; they cover adoption, a reused pid, a stall, a hard cap and a group with a child that ignores `TERM`.
- ADR 032's `checks` gains those tests.

### Non-goals

- Reaping stale locks and strays (rust-loop-reap).
- cgroups or containers.
