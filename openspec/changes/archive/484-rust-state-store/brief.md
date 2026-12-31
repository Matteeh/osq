---
queue_item: rust-state-store
queue_hash: sha256:ae89eee68c5c2e071512816399ed57c881e09e881e9f11544567112bb2782091
planner: null
date: 2026-12-31
---

### Goal

Inside the storage kernel, one module reads and writes the files of osq's state.

### Context

Step 3 of ADR 035 section 6 puts a database behind the storage kernel. A prototype on 2026-12-31 showed that this is a small change once every read and write of a path under `.run/` goes through one module with plain functions: read, write, append, rename, remove, list, size and time.

### Requirements

- Every byte osq writes, and every answer it gives, stays the same.
- A test fails when another file of the storage kernel opens a state file itself.

### Non-goals

- A database.
