---
queue_item: rust-database-adr
queue_hash: sha256:fd7ad7dc665dddae5d2b83a48928442f17ad951131d7f659a3440d150508e6dc
planner: null
date: 2026-12-23
---

### Goal

osq's own state leaves git for a database, as decided on 2026-12-23. This change writes only the decision, so that every item after it builds toward the same place.

### Context

- Most users are expected to use osq through a server. The local version stays supported, and real use decides later what is worth keeping.
- The archive holds 6,643 files of osq's state, 198 MB, and 4,365 files of proposals, tasks and spec changes, 16 MB. The 38 living specs are 2.7 MB and do not grow in number with each change.
- ADR 034 section 4 lays the foundation. ADR 003, 022 and 025 make committed files the truth today, and ADR 014 keeps every command working locally.

### Requirements

- The ADR decides, each with the options turned down and why:
  - which database, starting from SQLite first and Postgres when several machines serve one project;
  - what moves. The starting point: events, markers and results move; living specs, decisions and the code stay in git; archived plans are imported and no longer kept as files;
  - how agents and people read and edit what moved, as working copies;
  - how the archive is imported, how the import is checked, and how a project goes back if it fails;
  - backup and export, which git gives for free today;
  - what a team shares and how, given that a clone no longer carries osq's state.
- It keeps three promises: osq works fully on one machine, offline, with no server and no setup; the code, specs and decisions make sense from a plain clone; local history can be exported and moved to a server without losing anything.
- When the server and the local version want different things, the server decides the design and the promises above still hold.
- It names which parts of ADR 003, 022 and 025 it replaces, and the checks that will enforce it.

### Non-goals

- Any code, import or new dependency.
