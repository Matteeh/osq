---
queue_item: rust-state-backup
queue_hash: sha256:465de33ac2b61a35bd256eef7aaaa1834d9ccdb965d1f92e70585dc3cd6e5a11
planner: null
date: 2027-01-02
---

### Goal

osq copies a project's database once a day when something changed, keeps the newest copies, and says how to go back to one.

### Context

ADR 035 section 7. Without state in git, pushing no longer backs it up.

### Requirements

- `[state]` in `osq.toml` says how many backups stay and which folder they go to.
- A backup that fails is a warning and stops nothing.
- `osq doctor` warns while the backups are on the disk that holds the database.

### Non-goals

- A command that puts a backup back.
- A backup before an upgrade, which comes with the first new table version.
