---
queue_item: rust-state-one-clone
queue_hash: sha256:d9b0e8ffcd1e1a29cf514124c7eb4232bb490910e55c2ad27b80a717fc92dd54
planner: null
date: 2027-01-02
---

### Goal

Two clones of a project on one computer never work on the same database.

### Context

The id of the database is in `osq.toml`, so every clone has it. ADR 035 section 3 says one clone owns the state and the others are refused. That was not built yet. Without it two clones would give the same change number twice and run the same tasks.

### Requirements

- The first clone that runs osq owns the state, and its worktrees count as that clone.
- osq refuses to work in another clone and names the owner.
- When the owner's folder is gone, for example because it was moved, the next clone takes over.

### Non-goals

- Forwarding commands from another clone to the owner.
