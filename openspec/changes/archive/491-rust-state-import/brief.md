---
queue_item: rust-state-import
queue_hash: sha256:633fe890726c9b2fcac2ae0c11d7acfbd184687b7c2e17167173d2f580f0b1bd
planner: null
date: 2027-01-02
---

### Goal

One command that a human runs copies the state files of a project into a database, checks that each comes back byte for byte, and says what to do next.

### Context

Step 4 of ADR 035 section 6. The prototype copied 7,281 files in 11 seconds and read each one back.

### Requirements

- The command refuses while a watcher runs or a task is running.
- It changes no file of the project. When one file differs or cannot be read, it names the file and leaves no database behind.

### Non-goals

- Removing the state files from git.
- Backups, which are rust-state-backup.
