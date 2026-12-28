---
queue_item: rust-archive-records
queue_hash: sha256:0df84668e44604d769cd43a3902dfd67031ed1c2e0d26a86e8b41fc8120c429b
planner: null
date: 2026-12-28
---

### Goal

The same trial showed that Rust osq never says a change was archived, and that it commits its own temporary files. The first makes every later Rust change fail its checks; the second stops a change with `commit_failed`.

### Context

- rust-archive "Archive move" says the archive SHALL NOT append an `archived` event. 248 left that event to the loop, and no change ever built it. osq's own corpus tests `archive_corpus` and `replay_corpus` fail on a change archived without one, so after the first archive by Rust osq every later change's verify is red. The inbox's "Landed since last look" stays empty for the same reason.
- The tests `archive_move`, `archive_golden` and `archive_commit_failed` pin the missing event.
- `.run/delivered/` and `.run/delivery.lock` are committed with the change. `git add -A` runs while a delivery replaces `.run/delivered/.approve.tmp`, so git fails on a file that is gone. In the trial the archive commit failed this way twice out of two.

### Requirements

- An archived change's `.run/events/change.jsonl` ends with the `archived` event TypeScript writes, in the archive's own commit, once, also when the archive commit is retried.
- git never lists osq's cursors, delivery lock or temporary files, in a project that `osq init` set up earlier as well.
- A project where those files are already committed keeps working.
- osq's own corpus tests pass on a change that Rust osq archived.

### Non-goals

- Moving osq's state out of the change folder, which ADR 035 covers.
