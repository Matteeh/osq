---
queue_item: rust-lock-no-ghost-folder
queue_hash: sha256:d6bbeb8887ffcbc0e7e71db313343c87e768f38d07af7c4fcde55c49531d1e22
planner: null
date: 2026-12-31
---

### Goal

`osq land` accepts every change that has archived.

### Context

On 2026-12-31 467 had archived, but `osq land 467` said it had not. Event delivery lists the active changes and then takes each one's lock in turn. 467 was archived in between, so taking its lock made its old folder again, with only `.run/delivery.lock` and `.run/.gitignore` in it.

### Requirements

- Taking a change's lock never creates the change folder.
- Delivery passes over a change that moved before its turn, with no failure.

### Non-goals

- Who may hold the lock, and how long a command waits for it.
