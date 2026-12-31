---
queue_item: rust-state-export
queue_hash: sha256:f1b3286214941bcae0dd9304b17b621544c4314842da8ad0e539fa20769f77af
planner: null
date: 2026-12-31
---

### Goal

`osq export <folder>` writes everything osq knows about a project as plain files in today's layout, so nobody is ever locked in and the move to a database has a way back.

### Context

Step 2 of ADR 035 section 6, and section 7: export is also the format for leaving osq and for moving to a server. While the state is files, an export copies what storage gives it.

### Requirements

- An export of this repository holds every file of osq's state byte for byte, archive included.
- It goes through storage and not through a copy of the folders, so it still works when storage keeps the state in a database.
- A folder that already holds files is refused, and nothing in the project changes.
- The layout is described in the docs for people who read it without osq.

### Non-goals

- Import, backups, and the database itself.
