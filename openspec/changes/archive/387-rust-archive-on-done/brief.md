---
queue_item: rust-archive-on-done
queue_hash: sha256:5f6666a024ae02a67bbaacdc43244eddd3eafcbea5975978b660164ada231214
planner: null
date: 2026-11-11
---

### Goal

In the Rust loop nothing archives a finished change: a lane runs tasks and stops. ADR 031 makes archiving the archive feature's reaction, so a change goes from its last `done` to archived with no human and no loop code.

### Context

As of 2026-11-11:

- ADR 030 delivers events to the features that list them in `reacts_to`, at least once, to handlers safe to rerun. The run feature reacts to `lock_reaped` and the retry feature to `approved`; the archive feature reacts to nothing.
- TypeScript's `src/watcher/archiver.ts` archives when every task is done, and `archive-catch-up.ts` finishes an archive a crash interrupted.
- ADR 031's open list names this item: "The reactions, one item each: retry, archive, plan, validator, autopilot."

### Requirements

- The archive feature reacts to `done` and `done_manual`: when every task of the change is done, it archives the change as `osq archive <id>` does, gates included.
- A change with a task still open, a change already archived, and a second delivery of the same event change nothing.
- A failed gate is recorded as `osq archive` records it, and the reaction reports it as a reaction failure once, not on every pass.
- Tests drive the reaction through `run_command` and through a loop pass, and add their files to ADR 031's checks.

### Non-goals

- Landing after the archive; `rust-land-on-archived` does that.
- The validator.
