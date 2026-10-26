---
queue_item: stray-process-report
queue_hash: sha256:50d0f55c71e5cd5e1c60712d133e7dc6ccf0208b415ad0a3bbae49e435e6e233
planner: null
date: 2026-10-26
---

### Goal

A process that osq started (directly or through a test) and that outlived its run is visible within one stale-lock interval, instead of burning a CPU core for days unnoticed.

### Context

- The runaway loop from 268 ran from 2026-10-22 to 2026-10-24 and was found only because the machine was slow (load average about 33 on 16 cores). The process had no parent and its command line named nothing osq-specific.
- A stray is recognizable by its working directory or its open paths: an osq worktree under `~/.osq/worktrees/`, a change folder, or a temporary folder a test made, and by an age past `timeouts.staleLockSeconds` while no task or verify of that change is running.

### Requirements

- `osq doctor` prints a stray-processes line: ok when there are none, and otherwise each stray's pid, age, working directory and the start of its command line, with the command to stop it (`kill <pid>`, or `kill -9 <pid>` when it ignores TERM). Doctor never kills anything itself.
- The inbox shows one card while strays exist, naming the count and pointing to `osq doctor`.
- Strays are found by reading `/proc` on Linux. Where `/proc` is missing, the doctor line says the check did not run, and the inbox shows nothing.
- A process that belongs to a running task, verify, validator or planner (its pid or process group is recorded in that run's markers) is never reported.
- Scenario tests use a fake `/proc` folder: a stray, a process of a running task, a young process, and no `/proc`.

### Non-goals

- Killing or reaping strays automatically; that comes with the Rust watcher.
- Processes outside osq worktrees and temporary folders.
