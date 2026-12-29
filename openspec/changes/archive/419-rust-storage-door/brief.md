---
queue_item: rust-storage-door
queue_hash: sha256:a3ce2e581050522e96a19c3583b95d9765916dbb9d63acda796a4e50b465bc19
planner: null
date: 2026-12-28
---

### Goal

osq's state is moving to a database. That is only a change to the storage kernel if nothing else knows how the state is stored. This change stops new code from going around storage and moves the first feature behind it.

### Context

Measured on 2026-12-23: 92 source files in feature crates and 21 in kernel crates outside storage name `.run` or an event file themselves. ADR 034 section 4 has the rules.

### Requirements

- A linter gate counts the source files outside the storage kernel that name `.run` or an event file, and fails when a crate's count grows. The accepted count per crate is in one list that can only shrink.
- Storage offers typed functions that take a project and a change id, for appending an event, writing a marker together with its event, reading and moving a cursor, and taking a change's lock.
- One feature moves behind these functions completely and its count becomes zero. The plan picks it, and shows that every byte osq writes stays the same.
- The plan lists the facts that only a marker holds today, with no event for them.

### Non-goals

- Moving the other features. Each is a later item.
- Any database, or any change to a stored format.
