---
queue_item: rust-slow-git-keeps-work
queue_hash: sha256:14b2ee9d8b80a7efd1c970dcfaaea831547b835eb7059e854e9a9aa516d89447
planner: null
date: 2026-12-29
---

### Goal

When git is slow right after an agent finishes, osq keeps the agent's work and goes on by itself. When a run stops for any reason, the watcher's log says why.

### Context

On 2026-12-29 task 1 of 437 ended well, with exit code 0 and a written result. The machine was very busy, and the run stopped 10 seconds later, before its verify. The likely cause is `scope::snapshot` in `crates/features/run/src/feature/run.rs`, whose git call has the default limit of 10 seconds (`timeouts.gitSeconds`). The run gave an error, removed its lock and wrote no marker. The next pass found the agent's files and halted the change with `worktree_dirty`. A human had to throw the finished work away. The watcher's log said only `lane finished`.

### Requirements

- A git command that passes its time limit after the executor has exited does not end the task. osq tries it again, or finishes the task's end on a later pass, without starting the agent again.
- The same holds for a crash or a restart between the executor's exit and the end of the verify.
- When a run gives an error, the watcher's log names the change, the task and the error's text.
- A test proves it with a git that is slow once.

### Non-goals

- Raising the limits in general.
