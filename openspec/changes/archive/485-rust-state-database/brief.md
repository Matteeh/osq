---
queue_item: rust-state-database
queue_hash: sha256:9fcd3f69017548478a9a3bc8cb4197f1f56056b77b12eb908b0c1cb680f56835
planner: null
date: 2026-12-31
---

### Goal

A project whose `osq.toml` names a database keeps the state of its changes in it, and every osq command gives the same answers as with files.

### Context

ADR 035. The prototype of 2026-12-31 kept 467 changes in SQLite and gave the same output for 25 commands. Three changes that wait for each other were approved, run, archived and landed on it, and a dead task, a retry, a crash between a task's end and its commit, dirt and a rejection ended the same way as on files.

### Requirements

- The storage tests run against files and against a database.
- A record and the event that says so are written together or not at all.
- A database that is missing, or that a newer osq wrote, is an error that says what to do. It is never an empty project.
- Every write wakes the watcher and the dashboard at once.
- Logs, harness output and process records stay files. What an agent writes as its result is still a file, and osq takes it in.
- Without the setting nothing changes.

### Non-goals

- Moving an existing project.
- Backups.
