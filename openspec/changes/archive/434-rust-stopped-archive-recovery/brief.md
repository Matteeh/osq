---
planner: null
date: 2026-12-29
---

### Goal

An archive that was stopped halfway is finished by osq itself, and a change whose archive failed never says `running`.

### Context

On 2026-12-29 the landing of 433 installed a new osq build, and the watcher restarted for it in the middle of 422's archive. The leftover `.run/archive-specs.json` made every later try refuse, and `osq status` said `running` for two and a half hours while nothing ran.

### Requirements

- Archive puts a stopped archive's living specs back and archives the change again, both from the watcher and from `osq archive`.
- It never undoes an archive that is still running.
- `osq show`, `osq status` and `osq inbox` name a done change whose archive failed, with the command to run.

### Non-goals

- Making the watcher wait for an archive before it restarts.
