---
queue_item: rust-step-times
queue_hash: sha256:c1ddd0c316da1fae384450e7537c0c32ed662a798d678f6c36eca74020013110
planner: null
date: 2026-12-30
---

### Goal

A person can see how long a change waited for them and how long agents worked on it. Every change approved or built since the switch to Rust is missing these times today.

### Context

Found on 2026-12-30 while planning the dashboard's new report (454) and "Where it hurts" on the loop.

- Approval: TypeScript's approve wrote `approvedAt` into `.run/manifest.json`. Rust's approve writes `approved`, `base` and `approver` and no time. `read_change_times` in `rust-storage` still reads the manifest, so `approved` is null in `/api/graph` for every change approved in Rust. The last one with a time is 434.
- Work: `duration_ms` in `rust-storage` adds up pairs of `measures` events. A Rust run writes none, so `execution.durations` is empty. Its `started` and `exited` events do carry their times. Of the last 30 finished changes, 7 have a duration.
- Landing: only the land commit in git has this time. `landed` in `/api/graph` is the time of the `archived` event, so nobody can see how long a finished change waited for `osq land`.

### Requirements

- Approving in Rust records when the person approved. The time stays with the change through a stacked approval, a second approval, the archive and the land. The dashboard's `approved` shows it.
- The working time of a task comes from its `started` and `exited` events when it has no `measures` events, summed over its attempts. This also fills in the tasks Rust already ran.
- osq can tell when a change landed, apart from when it was archived. The meaning of today's `landed` field stays as it is.
- A time that was never recorded stays absent. It is not guessed.
- The documents the dashboard reads keep their speed on a long history.

### Non-goals

- The picture "Where it hurts" and the read operation it needs. They are planned with the dashboard once the times exist.
- Bringing back the approval times that were never written.
- The TypeScript commands.
